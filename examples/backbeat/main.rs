//! Backbeat applies a finite Titan velocity pattern to one saved BangerLab track.
//! Use BangerLab's own analyzer to validate the full score before and after.
use rusty_titan::{MAX_BYTES, Program, STEPS, Value};
use serde::Deserialize;
use serde_json::{Value as Json, json, value::RawValue};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::process::ExitCode;

const SCORE_LIMIT: usize = 16 * 1024 * 1024;
const PPQ: u32 = 960;
type Result<T> = std::result::Result<T, String>;

// Borrow only the fields needed for the projection. Unknown fields, including
// floats, are never serialized again. This also preserves the exact score seed.
#[derive(Deserialize)]
struct Score<'a> {
    schema: u8,
    bars: u32,
    meter: [u8; 2],
    #[serde(default)]
    timing: Vec<Change>,
    #[serde(borrow)]
    tracks: Vec<Track<'a>>,
}

#[derive(Deserialize)]
struct Change {
    bar: u32,
    meter: [u8; 2],
}

#[derive(Deserialize)]
struct Track<'a> {
    name: String,
    #[serde(borrow)]
    notes: Vec<Note<'a>>,
}

#[derive(Deserialize)]
struct Note<'a> {
    tick: u32,
    #[serde(borrow)]
    velocity: &'a RawValue,
}

fn bar_ticks([beats, unit]: [u8; 2]) -> Result<u32> {
    if !(1..=12).contains(&beats) || !matches!(unit, 2 | 4 | 8 | 16) {
        return Err("invalid meter".into());
    }
    Ok(u32::from(beats) * 4 * PPQ / u32::from(unit))
}

fn boundaries(score: &Score<'_>) -> Result<Vec<u32>> {
    if !matches!(score.schema, 1 | 2)
        || !(1..=256).contains(&score.bars)
        || (score.schema == 1 && !score.timing.is_empty())
    {
        return Err("unsupported score schema, bar count or conductor".into());
    }
    let mut width = bar_ticks(score.meter)?;
    let mut changes = score.timing.iter().peekable();
    let mut ticks = vec![0];
    for bar in 0..score.bars {
        if bar > 0
            && let Some(change) = changes.next_if(|c| c.bar == bar)
        {
            width = bar_ticks(change.meter)?;
        }
        ticks.push(ticks[bar as usize] + width);
    }
    if changes.next().is_some() {
        return Err("conductor bars must increase strictly inside the score".into());
    }
    Ok(ticks)
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text))
}

fn project(text: &str, track: &str, program: &Program) -> Result<(String, Json)> {
    let score: Score = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let bounds = boundaries(&score)?;
    let mut matches = score.tracks.iter().filter(|t| t.name == track);
    let selected = matches.next().ok_or("missing track")?;
    if matches.next().is_some() {
        return Err("ambiguous track".into());
    }
    let mut pattern = [0i64; STEPS];
    for (delta, value) in pattern.iter_mut().zip(program.output()) {
        let Value::Int(n @ -126..=126) = *value else {
            return Err("main must return i64 velocity deltas in -126..126 inclusive".into());
        };
        *delta = n;
    }

    let mut result = String::with_capacity(text.len());
    let mut cursor = 0;
    let mut counts = [0usize; STEPS];
    let mut changed = 0;
    let mut first = None;
    for (index, note) in selected.notes.iter().enumerate() {
        let tick = note.tick;
        let bar = bounds.partition_point(|&start| start <= tick) - 1;
        let end = bounds.get(bar + 1).ok_or("note starts outside the score")?;
        // Half-open bins in musical time. A late or early onset stays exactly
        // where it was. A held note is never split or retriggered.
        let step = ((tick - bounds[bar]) * STEPS as u32 / (end - bounds[bar])) as usize;
        counts[step] += 1;
        let token = note.velocity.get();
        let before = token.parse::<i64>().map_err(|_| "invalid velocity")?;
        if !(1..=127).contains(&before) {
            return Err(format!("note {index} has invalid velocity {before}"));
        }
        let after = before + pattern[step];
        if !(1..=127).contains(&after) {
            return Err(format!(
                "note {index}, bar {bar}, tick {tick}, step {step}: {before} -> {after} outside 1..127"
            ));
        }
        if before == after {
            continue;
        }

        // RawValue borrows a contiguous token from this exact &str. Verify the
        // offset and ordering before copying bytes around the changed integer.
        let start = token
            .as_ptr()
            .addr()
            .checked_sub(text.as_ptr().addr())
            .ok_or("invalid token origin")?;
        let stop = start
            .checked_add(token.len())
            .ok_or("invalid token length")?;
        if text.get(start..stop) != Some(token) {
            return Err("invalid token range".into());
        }
        result.push_str(text.get(cursor..start).ok_or("overlapping token ranges")?);
        result.push_str(&after.to_string());
        cursor = stop;
        changed += 1;
        if first.is_none() {
            let trace = program.why("main", step).map_err(|e| e.message)?;
            first = Some(
                json!({"index":index,"bar":bar,"tick":tick,"before":before,"after":after,"trace":trace}),
            );
        }
    }
    result.push_str(&text[cursor..]);
    if result.len() > SCORE_LIMIT {
        return Err("candidate exceeds BangerLab's score size limit".into());
    }
    let unused = (0..STEPS)
        .filter(|&i| pattern[i] != 0 && counts[i] == 0)
        .collect::<Vec<_>>();
    let report = json!({
        "v":1,"ok":true,"score":digest(text),"candidate":digest(&result),
        "program":program.revision(),"track":track,"bars":score.bars,"schema":score.schema,
        "deltas":pattern,"onsets":counts,"unused_nonzero_steps":unused,
        "notes":selected.notes.len(),"changed":changed,"first":first
    });
    Ok((result, report))
}

fn read(path: &str, limit: usize) -> Result<String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{path}: {e}"))?;
    if bytes.len() > limit {
        return Err(format!("{path} exceeds {limit} bytes"));
    }
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

fn run() -> Result<Json> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "expected UTF-8 arguments"))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if !(3..=4).contains(&args.len()) {
        return Err("usage: backbeat PROGRAM.ti SCORE.json TRACK [NEW.json]".into());
    }
    let program =
        Program::compile(&read(&args[0], MAX_BYTES)?).map_err(|err| json!(err).to_string())?;
    let (candidate, mut report) = project(&read(&args[1], SCORE_LIMIT)?, &args[2], &program)?;
    if let Some(path) = args.get(3) {
        if !path.ends_with(".json") {
            return Err("output must end in .json".into());
        }
        let mut file = File::create_new(path).map_err(|e| format!("{path}: {e}"))?;
        file.write_all(candidate.as_bytes())
            .and_then(|()| file.flush())
            .map_err(|e| format!("incomplete output at {path}: {e}"))?;
    }
    report["written"] = json!(args.get(3));
    Ok(report)
}

fn main() -> ExitCode {
    let result = run();
    let ok = result.is_ok();
    let reply = result.unwrap_or_else(|e| json!({"v":1,"ok":false,"error":e}));
    if writeln!(std::io::stdout().lock(), "{reply}").is_ok() && ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests;
