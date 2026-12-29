"""Run from the project root after a release build. Output one raw JSON document."""
import datetime
import hashlib
import json
import os
import platform
from pathlib import Path
import subprocess
import time

BIN = Path("target/release/titan")
RUST = Path("target/release/examples/fireflies")
SOURCE = Path("examples/moon.ti")
N = 24


def read(path):
    try:
        return Path(path).read_text().strip()
    except OSError:
        return None


def placement(pid):
    # Report sampled CPU, not a core residency estimate.
    root = Path("/proc") / str(pid)
    stat = read(root / "stat")
    status = read(root / "status") or ""
    group = read(root / "cgroup") or ""
    fields = dict(line.split(":", 1) for line in status.splitlines() if ":" in line)
    return {
        "cpu": int(stat.rsplit(")", 1)[1].split()[36]) if stat else None,
        "cgroups": [s for s in group.splitlines() if ":cpu:" in s or ":cpuset:" in s],
        **{k: fields.get(k, "").strip() or None for k in ("Cpus_allowed_list", "VmRSS", "VmHWM")},
    }


def environment():
    return {
        "date": datetime.datetime.now().astimezone().isoformat(),
        "parent": placement("self"),
        "mem_available": next((s for s in (read("/proc/meminfo") or "").splitlines()
                               if s.startswith("MemAvailable:")), None),
        "zone0": [read("/sys/class/thermal/thermal_zone0/" + f) for f in ("type", "temp")],
    }


def validate(reply):
    assert reply["ok"] and reply["base"] == hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    assert reply["result"] == [i % 4 == 0 for i in range(16)]


def collect():
    report = {
        "start": environment(), "arch": platform.machine(), "kernel": os.uname().release, "platform_release": platform.release(),
        "python": platform.python_version(), "n": N,
        "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        "dirty": bool(subprocess.check_output(["git", "status", "--porcelain"])),
        "rustc": subprocess.check_output(["rustc", "-vV"], text=True),
        "sha256": {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in (BIN, RUST, SOURCE)},
        "spawn_ns": [], "server_samples": [], "roundtrip_ns": {"run": [], "try": []},
        "wire_bytes": {}, "rust_samples": [],
    }
    # Elapsed wall time through child exit. No cache flush or terminal display.
    for _ in range(N):
        start = time.perf_counter_ns()
        out = subprocess.check_output([BIN, "run", SOURCE], timeout=10)
        report["spawn_ns"].append(time.perf_counter_ns() - start)
        validate(json.loads(out))

    def exchange(frame):
        proc.stdin.write(frame)
        proc.stdin.flush()
        return proc.stdout.readline()

    run = b'{"op":"run","id":1}\n'
    start = time.perf_counter_ns()
    with subprocess.Popen([BIN, "serve", SOURCE], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        first = exchange(run)
        report["first_server_ns"] = time.perf_counter_ns() - start
        base = json.loads(first)
        validate(base)
        attempt = (json.dumps({"op": "try", "id": 2, "base": base["base"],
                               "source": Path("examples/waltz.ti").read_text()}) + "\n").encode()
        for i in range(N):
            pair = [("run", run), ("try", attempt)]
            for label, request in (pair if i % 2 == 0 else reversed(pair)):
                start = time.perf_counter_ns()
                reply = exchange(request)
                report["roundtrip_ns"][label].append(time.perf_counter_ns() - start)
                report["wire_bytes"][label] = [len(request), len(reply)]
                result = json.loads(reply)
                if label == "run":
                    validate(result)
                else:
                    assert result["ok"] and result["result"]["witness"] == {
                        "step": 3, "before": False, "after": True}
            report["server_samples"].append(placement(proc.pid))
        proc.stdin.close()
        assert proc.wait(timeout=10) == 0
    # Periodic supervisor samples are outside the Rust process but can perturb it.
    with subprocess.Popen([RUST], stdout=subprocess.PIPE) as child:
        while child.poll() is None:
            report["rust_samples"].append(placement(child.pid))
            time.sleep(0.01)
        assert child.returncode == 0
        report["rust"] = [json.loads(line) for line in child.stdout]
        assert len(report["rust"]) == 4
    report["end"] = environment()
    return report


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    print(json.dumps(collect(), indent=2))
