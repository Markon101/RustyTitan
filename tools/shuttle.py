"""Shuttle coordinates trusted Rust item replacements without editing a checkout."""
import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
import difflib
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from verify_pool import verify

PARSER = Path(__file__).resolve().parents[1] / "target/debug/examples/rust_chunks"
MIB = 1024 * 1024


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


@dataclass
class Snapshot:
    root: Path
    tree: dict[str, bytes]
    executable: set[str]
    base: str


def snapshot(root):
    """Freeze current bytes of tracked regular files, including local modifications."""
    root = root.resolve(strict=True)
    require((root / ".git").exists(), "run at the root of a Git checkout")
    files = subprocess.check_output(["git", "ls-files", "-z"], cwd=root).split(b"\0")[:-1]
    tree, executable, manifest = {}, set(), []
    total = 0
    for raw in files:
        name = raw.decode()
        path = root / name
        require(name not in tree, f"unmerged path: {name}")
        require(path.resolve() == path and path.is_file(), f"need a regular file: {name}")
        total += path.stat().st_size
        require(total <= 32 * MIB, "tracked snapshot exceeds 32 MiB")
        data = tree[name] = path.read_bytes()
        if path.stat().st_mode & 0o111:
            executable.add(name)
        manifest.append([name, name in executable, digest(data)])
    require("Cargo.lock" in tree and "Cargo.toml" in tree, "track Cargo.toml and Cargo.lock")
    base = digest(json.dumps(manifest, separators=(",", ":")).encode())
    return Snapshot(root, tree, executable, base)


def parse(files, threads):
    """Send all files in one process call. Pair by request order."""
    require(PARSER.is_file(), "build with cargo build --locked --offline --example rust_chunks")
    sources = [data.decode() for data in files.values()]
    proc = subprocess.run([PARSER, str(threads)], input=json.dumps(sources).encode(),
                          capture_output=True, timeout=60)
    if proc.returncode:
        message = proc.stderr.decode(errors="replace")[:600]
        match = re.search(r"input (\d+):", message)
        name = list(files)[int(match[1])] if match else "batch"
        raise ValueError(f"cannot parse {name}: {message}")
    return dict(zip(files, json.loads(proc.stdout), strict=True))


def index(snap, threads, requested=None):
    # Pin the entire tree but parse only the requested files on the hot path.
    def needed(path):
        return requested is None or any(k.startswith(path + "#") for k in requested)

    files = {k: v for k, v in snap.tree.items() if k.endswith(".rs") and needed(k)}
    parsed = parse(files, threads)
    chunks = {}
    for path, rows in parsed.items():
        counts = Counter(row["name"] for row in rows)
        for row in rows:
            name = row["name"]
            key = f"{path}#{name}"
            if counts[name] > 1:
                key += f"@{row['start']}"
            require(key not in chunks, f"ambiguous item: {key}")
            chunks[key] = dict(row, path=path)
    return chunks


def packet(snap, chunks, key):
    require(key in chunks, f"unknown or ambiguous item: {key}")
    row = chunks[key]
    source = snap.tree[row["path"]][row["start"]:row["end"]]
    return dict(v=1, base=snap.base, chunk=key, sha256=digest(source),
                source=source.decode(), **row)


def edits(snap, chunks, plan):
    require(isinstance(plan, dict) and set(plan) == {"v", "base", "changes"}
            and type(plan["v"]) is int and plan["v"] == 1, "expected v1, base and changes")
    require(plan["base"] == snap.base, "stale base, request a fresh index")
    changes = plan["changes"]
    require(type(changes) is list and 1 <= len(changes) <= 64, "expected 1..64 changes")
    ids, writers = set(), {}
    for edit in changes:
        require(type(edit) is dict and set(edit) == {"id", "chunk", "source", "reads"},
                "change needs id, chunk, source and reads")
        label, key = edit["id"], edit["chunk"]
        require(isinstance(label, str) and re.fullmatch(r"[A-Za-z0-9_.-]{1,64}", label)
                and label not in ids, "invalid or duplicate change id")
        ids.add(label)
        require(type(key) is str and key in chunks, f"{label}: unknown or ambiguous item")
        require(key not in writers, f"{key}: multiple writers")
        writers[key] = label
        source = edit["source"]
        require(type(source) is str and 0 < len(source.encode()) <= 65536,
                f"{label}: expected 1..65536 UTF-8 bytes")
        require(source != packet(snap, chunks, key)["source"], f"{label}: no change")
        require(type(edit["reads"]) is list and
                all(type(k) is str and k in chunks for k in edit["reads"]),
                f"{label}: invalid read set")
    for edit in changes:
        for dep in edit["reads"]:
            if dep in writers and dep != edit["chunk"]:
                raise ValueError(f"{edit['id']} reads {dep} rewritten by {writers[dep]}")
    return changes


def splice(data, rows):
    """Use offsets in the frozen input. Reconstruct from left to right."""
    out = bytearray()
    cursor = 0
    for start, end, payload in sorted(rows):
        require(cursor <= start < end <= len(data), "overlapping edits")
        out.extend(data[cursor:start])
        out.extend(payload)
        cursor = end
    out.extend(data[cursor:])
    return bytes(out)


def assemble(snap, chunks, changes, threads):
    by_file, expected = defaultdict(list), defaultdict(list)
    for edit in changes:
        row = chunks[edit["chunk"]]
        by_file[row["path"]].append((row["start"], row["end"], edit["source"].encode()))
    joined = {}
    for path, replacements in by_file.items():
        joined[path] = splice(snap.tree[path], replacements)
        sizes = {start: len(text) for start, _, text in replacements}
        shift = 0
        for row in chunks.values():
            if row["path"] != path:
                continue
            start, end = row["start"], row["end"]
            width = sizes.get(start, end - start)
            expected[path].append(dict(name=row["name"], kind=row["kind"],
                                       start=start + shift, end=start + shift + width))
            shift += width - (end - start)
    # A second parse must recover exactly the old items at their shifted spans.
    # This catches extra declarations and edits swallowing the next item.
    for path, actual in parse(joined, threads).items():
        require(actual == expected[path], f"{path}: item shape changed, supply one exact item per edit")
    return joined


def patch(snap, updated):
    parts = []
    for name, new in sorted(updated.items()):
        old = snap.tree[name].decode().splitlines(keepends=True)
        new = new.decode().splitlines(keepends=True)
        for line in difflib.unified_diff(old, new, "a/" + name, "b/" + name):
            parts.append(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n")
    return "".join(parts)


def run_plan(snap, chunks, plan, threads, mode, jobs, warm=False):
    changes = edits(snap, chunks, plan)
    updated = assemble(snap, chunks, changes, threads)
    report = dict(v=1, base=snap.base, scope=mode, changes=[e["id"] for e in changes],
                  changed_files={k: digest(v) for k, v in updated.items()})
    if mode == "preview":
        return dict(report, ok=True, verified=False)
    trees = {"base": snap.tree}
    if mode == "each":
        # Each isolated revision is compiled from the same frozen input.
        for edit in changes:
            row = chunks[edit["chunk"]]
            path = row["path"]
            data = splice(snap.tree[path], [(row["start"], row["end"], edit["source"].encode())])
            trees["edit." + edit["id"]] = snap.tree | {path: data}
    trees["merged"] = snap.tree | updated
    out = Path(tempfile.mkdtemp(prefix="rusty-shuttle-"))
    report["out"] = str(out)
    report["jobs"] = jobs
    report["warm"] = warm
    (out / "review.diff").write_text(patch(snap, updated), encoding="utf-8")
    (out / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    checks = verify(snap.root, trees, out, jobs, snap.executable, warm)
    # Keep raw evidence and source snapshots, release only our own object caches.
    for worker in out.glob("worker-*"):
        shutil.rmtree(worker)
    current = snapshot(snap.root).base
    ok = current == snap.base and all(check["ok"] for check in checks.values())
    report.update(ok=ok, verified=ok, stale=current != snap.base, checks=checks,
                  unique_trees=sum(c["reused_from"] is None for c in checks.values()))
    (out / "report.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    return report


def dispatch(snap, chunks, keys):
    """One independent plan per item. Workers do not share a writable file."""
    require(1 <= len(keys) <= 64 and len(set(keys)) == len(keys), "choose 1..64 distinct items")
    items = [packet(snap, chunks, key) for key in keys]
    require(all(len(item["source"].encode()) <= 65536 for item in items), "item exceeds 64 KiB")
    out = Path(tempfile.mkdtemp(prefix="rusty-items-"))
    files = {}
    for i, item in enumerate(items):
        change = dict(id=f"p{i:02}", chunk=item["chunk"], source=item["source"], reads=[])
        path = out / f"p{i:02}.json"
        path.write_text(json.dumps(dict(v=1, base=snap.base, changes=[change]),
                                   ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        files[change["chunk"]] = str(path)
    return dict(v=1, base=snap.base, out=str(out), files=files)


def load_plans(paths, base):
    require(len(paths) <= 64, "at most 64 plans")
    require(sum(p.stat().st_size for p in paths) <= 8 * MIB, "plans exceed 8 MiB")
    combined = []
    keys = set()
    for path in paths:
        obj = json.loads(path.read_bytes())
        require(type(obj) is dict and set(obj) == {"v", "base", "changes"}
                and type(obj["v"]) is int and obj["v"] == 1, f"{path}: invalid plan")
        require(obj["base"] == base, f"{path}: stale base")
        changes = obj["changes"]
        require(type(changes) is list and 1 <= len(changes) <= 64, "expected 1..64 changes")
        for change in changes:
            require(type(change) is dict and type(change.get("chunk")) is str
                    and type(change.get("reads")) is list and len(change["reads"]) <= 64
                    and all(type(k) is str for k in change["reads"]), "invalid change")
            keys.add(change["chunk"])
            keys.update(change["reads"])
        combined.extend(changes)
        require(len(combined) <= 64, "at most 64 changes")
    return dict(v=1, base=base, changes=combined), keys


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--root", type=Path, default=Path.cwd())
    cli.add_argument("--threads", type=int, choices=range(1, 9), default=4)
    commands = cli.add_subparsers(dest="op", required=True)
    commands.add_parser("index")
    commands.add_parser("show").add_argument("chunk")
    commands.add_parser("dispatch").add_argument("chunks", nargs="+")
    commands.add_parser("preview").add_argument("plans", type=Path, nargs="+")
    test = commands.add_parser("verify", help="execute trusted code in private copies")
    test.add_argument("plans", type=Path, nargs="+")
    test.add_argument("--jobs", type=int, choices=range(1, 5), default=2)
    test.add_argument("--warm", action="store_true", help="keep per-worker dependency artifacts")
    test.add_argument("--mode", choices=["each", "joined"], default="each")
    args = cli.parse_args()
    snap = snapshot(args.root)
    if args.op == "index":
        return dict(v=1, base=snap.base, chunks=index(snap, args.threads))
    if args.op == "show":
        return packet(snap, index(snap, args.threads, [args.chunk]), args.chunk)
    if args.op == "dispatch":
        return dispatch(snap, index(snap, args.threads, args.chunks), args.chunks)
    plan, keys = load_plans(args.plans, snap.base)
    return run_plan(snap, index(snap, args.threads, keys), plan, args.threads,
                    getattr(args, "mode", "preview"), getattr(args, "jobs", 1),
                    getattr(args, "warm", False))


if __name__ == "__main__":
    try:
        result = main()
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        result = dict(v=1, ok=False, error=str(exc))
    print(json.dumps(result, separators=(",", ":")))
    sys.exit(0 if result.get("ok", True) else 1)
