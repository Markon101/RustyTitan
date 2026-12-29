"""Short local throughput scout. Run from RustyTitan with the debug parser built."""
from datetime import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from time import monotonic_ns

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from test_shuttle import fixture
import shuttle


def placement(pid="self"):
    try:
        directory = Path("/proc") / str(pid)
        group = (directory / "cgroup").read_text().splitlines()
        status = (directory / "status").read_text().splitlines()
        fields = (directory / "stat").read_text().rsplit(")", 1)[-1].split()
        return dict(cpu=int(fields[36]), allowed=next(line for line in status
                    if line.startswith("Cpus_allowed_list:")).split()[-1],
                    groups=[line for line in group if ":cpu:" in line or ":cpuset:" in line])
    except (OSError, StopIteration, IndexError, ValueError):
        return None


def sample(snap, chunks, plan, mode, workers):
    # Sample only supervisor-owned Cargo processes. The probes add overhead.
    start = placement()
    real_popen = subprocess.Popen
    observed = []

    def launch(*args, **kwargs):
        proc = real_popen(*args, **kwargs)
        if proc.args[:2] == ["cargo", "test"]:
            observed.append(placement(proc.pid))
        return proc

    subprocess.Popen = launch
    try:
        begin = monotonic_ns()
        report = shuttle.run_plan(snap, chunks, plan, 4, mode, workers)
        elapsed = monotonic_ns() - begin
    finally:
        subprocess.Popen = real_popen
    if not report["verified"]:
        raise RuntimeError(report)
    checks = report["checks"]
    return dict(mode=mode, jobs=workers, ns=elapsed, unique_trees=report["unique_trees"],
                result=report["changed_files"], before=start, after=placement(),
                launches=observed, checks={k: {field: v[field] for field in
                    ("started_ns", "ended_ns", "worker", "passed")} for k, v in checks.items()})


def main():
    with tempfile.TemporaryDirectory() as directory:
        snap, chunks, plan = fixture(Path(directory), 13)
        # Keep note0 fixed so the joint invariant holds for all 12 edits.
        plan["changes"].pop(0)
        results = [sample(snap, chunks, plan, *config) for config in
                   [("each", 1), ("each", 4), ("joined", 2)]]
        if any(r["result"] != results[0]["result"] for r in results):
            raise RuntimeError("different candidates")
        print(json.dumps(dict(date=datetime.now().astimezone().isoformat(),
            revision=subprocess.check_output(["git","rev-parse","HEAD"], text=True).strip(),
            platform=os.uname().machine, kernel=os.uname().release,
            cargo=subprocess.check_output(["cargo","--version"], text=True).strip(),
            base=snap.base, count=len(plan["changes"]), results=results), indent=2))


if __name__ == "__main__":
    main()
