"""Check first nonempty tracks against an independent score oracle. No rendering."""
from collections import Counter
from fractions import Fraction
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ADAPTER = Path("target/release/examples/backbeat")
PULSE = Path("examples/backbeat/pulse.ti")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inspect_score(exe, path):
    result = subprocess.run([exe, "analyze", path], capture_output=True, timeout=30)
    if result.returncode:
        raise ValueError(result.stderr.decode(errors="replace")[:200])
    return json.loads(result.stdout)


def predict(score, track):
    # Expand bars in order, independent of the adapter's binary search.
    meters = {0: score["meter"], **{c["bar"]: c["meter"] for c in score.get("timing", [])}}
    notes = iter(track["notes"])
    note = next(notes, None)
    meter = score["meter"]
    start = 0
    bins = [0] * 16
    overflow = False
    for bar in range(score["bars"]):
        meter = meters.get(bar, meter)
        width = Fraction(*meter) * 3840
        while note and note["tick"] < start + width:
            phase = Fraction(note["tick"] - start, width)
            assert 0 <= phase < 1
            step = int(16 * phase)
            bins[step] += 1
            note["velocity"] += (8, -4, -16, -28)[step % 4]
            overflow |= not 1 <= note["velocity"] <= 127
            note = next(notes, None)
        start += width
    assert note is None
    return bins, overflow


def check(lab, path, directory):
    exe = lab / "target/release/bangerlab"
    raw = path.read_bytes()
    record = {"sha256": digest(raw)}
    try:
        summary = inspect_score(exe, path)
    except ValueError as err:
        return dict(record, status="invalid_input", reason=str(err))
    expected = json.loads(raw)
    track = next((t for t in expected["tracks"] if t["notes"]), None)
    if track is None:
        return dict(record, status="empty")
    bins, overflow = predict(expected, track)
    record.update(schema=expected["schema"], timing=bool(expected.get("timing")),
                  track=track["name"], notes=sum(bins))
    out = directory / "candidate.json"
    proc = subprocess.run([ADAPTER, PULSE, path, track["name"], out],
                          capture_output=True, timeout=30)
    report = json.loads(proc.stdout)
    assert path.read_bytes() == raw, path
    if overflow:
        assert proc.returncode == 1 and not report["ok"] and not out.exists(), report
        assert "outside 1..127" in report["error"], report
        return dict(record, status="range_rejected", reason=report["error"])
    assert proc.returncode == 0 and report["ok"], report
    candidate = out.read_bytes()
    assert json.loads(candidate) == expected, path
    assert report["score"] == record["sha256"] and report["candidate"] == digest(candidate)
    assert report["onsets"] == bins and report["changed"] == sum(bins)
    assert inspect_score(exe, out) == summary
    return dict(record, status="accepted", candidate=report["candidate"])


def sweep(lab):
    rows = []
    for path in sorted((lab / "runs").rglob("score.json")):
        with tempfile.TemporaryDirectory(dir="target") as tmp:
            rows.append(check(lab, path, Path(tmp)))
    assert rows, "no score.json under the supplied runs directory"
    return {"adapter": digest(ADAPTER.read_bytes()), "program": digest(PULSE.read_bytes()),
            "bangerlab": digest((lab / "target/release/bangerlab").read_bytes()),
            "files": len(rows), "unique_inputs": len({r["sha256"] for r in rows}),
            "status": Counter(r["status"] for r in rows), "rows": rows}


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("Run python3 experiments/backbeat.py ../BangerLab with assertions enabled")
    print(json.dumps(sweep(Path(sys.argv[1])), indent=2))
