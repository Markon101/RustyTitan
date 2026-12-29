//! Print editable Rust items from one UTF-8 source file on stdin as JSON.
//!
//! Ranges are half-open byte offsets into the **original** source. Names are
//! display labels only. Two trait impls or cfg branches can share a label.
//! Callers must pin the source and range, and reject ambiguous name lookups.
//!
//! This is a syntax index. It doesn't expand macros, evaluate cfg, resolve
//! types or prove edits independent. Modules and traits are indivisible here.
//! Imports, impl headers, non-path impls, unnamed macros and loose comments
//! outside items stay out of scope. Reparse and verify the assembled file.

use serde::Serialize;
use std::io::{self, Read, Write};
use syn::{ImplItem, Item, Type, spanned::Spanned};

#[derive(Debug, Serialize)]
struct Chunk {
    name: String,
    kind: &'static str,
    start: usize,
    end: usize,
}

fn chunks(source: &str) -> syn::Result<Vec<Chunk>> {
    let file = syn::parse_file(source)?;
    // syn strips an optional BOM and shebang (up to but excluding LF)
    // before tokenization. proc_macro2 counts bytes in that suffix.
    let prefix = source.len() - source.strip_prefix('\u{feff}').unwrap_or(source).len()
        + file.shebang.as_deref().map_or(0, str::len);
    let mut result = Vec::new();
    let mut previous_end = 0;
    let mut push = |span: proc_macro2::Span, name, kind| {
        let range = span.byte_range();
        let start = prefix + range.start;
        let end = prefix + range.end;
        if start < previous_end || start >= end || source.get(start..end).is_none() {
            return Err(syn::Error::new(span, "invalid or overlapping item range"));
        }
        previous_end = end;
        result.push(Chunk {
            name,
            kind,
            start,
            end,
        });
        Ok(())
    };

    for item in &file.items {
        let (ident, kind) = match item {
            Item::Fn(f) => (&f.sig.ident, "fn"),
            Item::Const(c) if c.ident != "_" => (&c.ident, "const"),
            Item::Static(s) => (&s.ident, "static"),
            Item::Type(t) => (&t.ident, "type"),
            Item::Struct(s) => (&s.ident, "struct"),
            Item::Enum(e) => (&e.ident, "enum"),
            Item::Union(u) => (&u.ident, "union"),
            Item::Trait(t) => (&t.ident, "trait"),
            Item::TraitAlias(t) => (&t.ident, "trait_alias"),
            Item::Mod(m) => (&m.ident, "mod"),
            Item::Macro(m) => match &m.ident {
                Some(id) => (id, "macro"),
                None => continue,
            },
            Item::Impl(block) => {
                let Type::Path(ty) = block.self_ty.as_ref() else {
                    continue;
                };
                let Some(owner) = ty.path.segments.last() else {
                    continue;
                };
                for member in &block.items {
                    let (id, kind) = match member {
                        ImplItem::Fn(f) => (&f.sig.ident, "method"),
                        ImplItem::Const(c) if c.ident != "_" => (&c.ident, "const"),
                        ImplItem::Type(t) => (&t.ident, "type"),
                        _ => continue,
                    };
                    push(member.span(), format!("{}::{id}", owner.ident), kind)?;
                }
                continue;
            }
            _ => continue,
        };
        push(item.span(), ident.to_string(), kind)?;
    }
    Ok(result)
}

/// Amortize process startup across files. Parser state stays on its worker.
/// Input and output use the same order regardless of thread completion order.
fn batch(files: &[String], jobs: usize) -> Result<Vec<Vec<Chunk>>, String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    if !(1..=8).contains(&jobs) {
        return Err("expected 1..8 parser workers".into());
    }
    let next = AtomicUsize::new(0);
    let mut ordered: Vec<Vec<Chunk>> = (0..files.len()).map(|_| Vec::new()).collect();
    std::thread::scope(|scope| {
        let workers = (0..jobs.min(files.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(source) = files.get(index) else {
                            break;
                        };
                        done.push((
                            index,
                            chunks(source).map_err(|e| format!("input {index}: {e}")),
                        ));
                    }
                    done
                })
            })
            .collect::<Vec<_>>();
        let mut results = Vec::with_capacity(files.len());
        for worker in workers {
            results.extend(worker.join().map_err(|_| "parser worker failed")?);
        }
        results.sort_unstable_by_key(|(i, _)| *i);
        for (i, row) in results {
            ordered[i] = row?;
        }
        Ok(ordered)
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let mut out = io::stdout().lock();
    if let Some(jobs) = std::env::args().nth(1) {
        let files: Vec<String> = serde_json::from_str(&input)?;
        serde_json::to_writer(&mut out, &batch(&files, jobs.parse()?)?)?;
    } else {
        serde_json::to_writer(&mut out, &chunks(&input)?)?;
    }
    writeln!(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_include_docs_and_attributes_in_original_bytes() {
        let item = "/// 🎵\r\n#[inline]\r\npub fn café() { let _ = \"⭐\"; }";
        let member = "/** beat */\r\n    fn tick(&self) {}";
        let source = format!(
            "\u{feff}#!/bin/rust\r\n//! Intro 🎹\r\n  {item}  // tail\r\nimpl<T> crate::Kit<T> {{\r\n    {member}\r\n}}"
        );
        let index = chunks(&source).unwrap();
        assert_eq!(index.len(), 2);
        assert_eq!(index[0].name, "café");
        assert_eq!(index[1].name, "Kit::tick");
        for (chunk, expected) in index.iter().zip([item, member]) {
            assert_eq!(&source[chunk.start..chunk.end], expected);
        }
    }

    #[test]
    fn ambiguous_labels_keep_distinct_ranges() {
        let source = "impl A for S { fn f() {} } impl B for S { fn f() { g() } }";
        let index = chunks(source).unwrap();
        assert_eq!(index.len(), 2);
        assert!(index.iter().all(|c| c.name == "S::f" && c.kind == "method"));
        assert!(index[0].end < index[1].start);
        assert_eq!(&source[index[1].start..index[1].end], "fn f() { g() }");
    }

    #[test]
    fn split_impl_members_and_skip_unnamed_code() {
        let source = "use a::b; expand!(); const _: () = (); struct S;
            impl X for S { type T = u8; const N: u8 = 1; expand!(); }
            mod kit { fn nested() {} }";
        let index = chunks(source).unwrap();
        let labels: Vec<_> = index.iter().map(|c| (c.name.as_str(), c.kind)).collect();
        assert_eq!(
            labels,
            [
                ("S", "struct"),
                ("S::T", "type"),
                ("S::N", "const"),
                ("kit", "mod")
            ]
        );
        assert_eq!(&source[index[1].start..index[1].end], "type T = u8;");
    }

    #[test]
    fn parallel_order_is_stable() {
        let files = (0..50)
            .map(|i| format!("fn item_{i}() {{}}"))
            .collect::<Vec<_>>();
        let one = batch(&files, 1).unwrap();
        let many = batch(&files, 8).unwrap();
        assert_eq!(one.len(), files.len());
        for (i, row) in many.iter().enumerate() {
            assert_eq!(row[0].name, format!("item_{i}"));
        }
        assert_eq!(
            serde_json::to_value(one).unwrap(),
            serde_json::to_value(many).unwrap()
        );
        assert!(batch(&files, 0).is_err());
    }

    #[test]
    fn broken_file_does_not_yield_a_partial_index() {
        assert!(chunks("fn good() {} fn broken(").is_err());
    }
}
