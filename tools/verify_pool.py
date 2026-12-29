"""Run Rust checks on trusted local snapshots. This is NOT a security sandbox.

Cargo runs build scripts, procedural macros and test programs with the caller's
permissions. Offline mode only constrains Cargo's dependency resolution. Use
self-contained workspaces, cached registry dependencies and independent tests.
"""

from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import fcntl
import hashlib
import queue
import json
import os
from pathlib import Path
import signal
import re
import time
import subprocess


_TIMEOUT = 180  # Seconds per Cargo invocation, including its children.


def _cargo(source, target, log, *args, stdout=None):
    env = dict(
        os.environ,
        CARGO_TARGET_DIR=str(target),
        CARGO_BUILD_BUILD_DIR=str(target),
        CARGO_TERM_COLOR="never",
        CARGO_INCREMENTAL="0",
    )
    command = ["cargo", args[0], "--offline", "--locked", *args[1:]]
    log.write(("$ " + " ".join(command) + "\n").encode())
    log.flush()
    with subprocess.Popen(
        command,
        cwd=source,
        env=env,
        stdin=subprocess.DEVNULL,
        stdout=stdout or log,
        stderr=log,
        start_new_session=True,
    ) as proc:
        try:
            status = proc.wait(timeout=_TIMEOUT)
        except subprocess.TimeoutExpired:
            # Only terminate descendants in this invocation's own process group.
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise
        if status:
            raise subprocess.CalledProcessError(status, command)


def _populate(source, tree, executable):
    if "Cargo.toml" not in tree or "Cargo.lock" not in tree:
        raise ValueError("expected a root Cargo.toml and Cargo.lock")
    source.mkdir()
    for name, contents in tree.items():
        path = Path(name)
        if path.is_absolute() or ".." in path.parts:
            raise ValueError("expected a relative path within the snapshot")
        dest = source / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open("xb") as file:
            file.write(contents)
        if name in executable:
            dest.chmod(0o700)


def _packages(source, target, log):
    path = source.parent / "metadata.json"
    with path.open("xb") as output:
        _cargo(source, target, log, "metadata", "--format-version", "1",
               "--no-deps", stdout=output)
    data = json.loads(path.read_bytes())
    if (Path(data["workspace_root"]).resolve() != source
            or Path(data["target_directory"]).resolve() != target
            or Path(data.get("build_directory", target)).resolve() != target):
        raise ValueError("unexpected Cargo workspace or artifact directory")
    names = [package["name"] for package in data["packages"]]
    members = {Path(p["manifest_path"]).parent.resolve() for p in data["packages"]}
    for package in data["packages"]:
        for dep in package["dependencies"]:
            if dep.get("path") and Path(dep["path"]).resolve() not in members:
                raise ValueError("path dependencies must be workspace members")
    if not names:
        raise ValueError("empty Cargo workspace")
    return names


def _passed_tests(path):
    """Collect successful libtest names per harness, ignoring doctest line shifts."""
    names = Counter()
    harness = ""
    with path.open("rb") as log:
        for raw in log:
            line = raw.decode(errors="replace").strip()
            if line.startswith(("Running ", "Doc-tests ")):
                harness = line.split(" (", 1)[0]
            if line.startswith("test ") and line.endswith(" ... ok"):
                name = re.sub(r"\(line [0-9]+\)", "(line)", line[5:-7])
                names[harness + " / " + name] += 1
    return names


def _check(case, tree, target, executable):
    started = time.monotonic_ns()
    source = case / "tree"
    path = case / "cargo.log"
    phase = "prepare"
    result = dict(ok=False, log=str(path), diagnostic="", reused_from=None)
    try:
        case.mkdir()
        with path.open("xb") as log:
            _populate(source, tree, executable)
            phase = "metadata"
            packages = _packages(source, target, log)
            # Different source directories alone are insufficient. Evict the
            # workspace artifacts regardless of file mtimes before every test.
            phase = "clean"
            selection = [arg for name in packages for arg in ("-p", name)]
            if target.exists():
                _cargo(source, target, log, "clean", "--target-dir", str(target), *selection)
            for phase in ("all-targets", "doc"):
                _cargo(source, target, log, "test", "--workspace", "-j", "1", "--" + phase,
                       "--target-dir", str(target), "--", "--test-threads=1")
        phase = "evidence"
        with path.open("rb") as output:
            result["passed"] = sum(int(m[1]) for line in output
                                   if (m := re.match(rb"test result: ok[.] (\d+) passed", line)))
        if result["passed"] == 0:
            raise ValueError("no passing libtest cases observed")
        phase = "passed"
        result["ok"] = True
    except subprocess.CalledProcessError as error:
        with path.open("rb") as log:
            log.seek(max(0, path.stat().st_size - 4096))
            tail = log.read().decode(errors="replace").strip()[-700:]
        result["diagnostic"] = f"cargo exited {error.returncode}\n{tail}"
    except subprocess.TimeoutExpired:
        result["diagnostic"] = f"cargo timed out after {_TIMEOUT}s"
    except (OSError, ValueError, KeyError, TypeError) as error:
        result["diagnostic"] = str(error)[:700]
    return dict(result, phase=phase, started_ns=started, ended_ns=time.monotonic_ns(),
                worker=target.name)


@contextmanager
def _slot(root, out, tree, index, warm):
    """One owner across processes. A busy slot falls back to private builds."""
    private = out / f"worker-{index}"
    if not warm:
        yield private, "private"
        return
    # Namespace persistent caches by checkout and dependency declarations.
    # Cargo still validates its own fingerprints. No test result is persisted.
    key = hashlib.sha256(os.fsencode(root.resolve()))
    for path, data in sorted(tree.items()):
        if Path(path).name in ("Cargo.toml", "Cargo.lock") or path.startswith(".cargo/"):
            key.update(path.encode() + b"\0" + hashlib.sha256(data).digest())
    slots = Path(__file__).resolve().parents[1] / "target/shuttle-cache" / key.hexdigest()
    if slots.resolve() != slots:
        raise ValueError("refusing redirected cache directory")
    slots.mkdir(parents=True, exist_ok=True)
    with (slots / f"slot-{index}.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            yield private, "busy-private"
            return
        target = slots / f"worker-{index}"
        if target.is_symlink():
            raise ValueError("refusing symlinked Cargo cache")
        yield target, "existing" if target.exists() else "new"


def verify(
    root: Path, snapshots: dict[str, dict[str, bytes]], out: Path, jobs: int,
    executable: set[str] | frozenset[str] = frozenset(), warm: bool = False
) -> dict:
    """Test full tracked trees once each in a fresh private output directory.

    The caller supplies validated relative paths and regular file bytes. Each
    result carries ok, phase, diagnostic, log (absolute path) and reused_from
    (canonical label for an exact duplicate, otherwise None). Failures are
    shared too. Preserve out while reviewing the raw logs.
    """
    if type(jobs) is not int or not 1 <= jobs <= 4:
        raise ValueError("jobs must be an integer from 1 to 4")
    out = out.resolve(strict=True)
    if not out.is_dir() or out == root.resolve() or out == (root / "target").resolve():
        raise ValueError("expected a private output directory")
    if not snapshots:
        return {}

    # Dict insertion order determines the first label and stable case numbers.
    seen = {}
    owners = {
        label: seen.setdefault(frozenset(tree.items()), label)
        for label, tree in snapshots.items()
    }
    tasks = list(enumerate(seen.values()))
    count = min(jobs, len(tasks))

    pending = queue.SimpleQueue()
    for task in tasks:
        pending.put(task)

    def worker(index):
        done = {}
        with _slot(root, out, next(iter(snapshots.values())), index, warm) as (target, slot):
            while True:
                try:
                    n, label = pending.get_nowait()
                except queue.Empty:
                    return done
                result = _check(out / f"case-{n}", snapshots[label], target, executable)
                done[label] = dict(result, slot=slot)

    checks = {}
    with ThreadPoolExecutor(max_workers=count) as pool:
        for batch in pool.map(worker, range(count)):
            checks.update(batch)
    if "base" in checks and checks["base"]["ok"]:
        required = _passed_tests(Path(checks["base"]["log"]))
        for result in checks.values():
            if not result["ok"]:
                continue
            actual = _passed_tests(Path(result["log"]))
            missing = required - actual
            if missing or sum(actual.values()) != result["passed"]:
                reason = f"lost passing test: {next(iter(missing))}" if missing else "unrecognized libtest output"
                result.update(ok=False, phase="evidence", diagnostic=reason[:700])
    return {
        label: dict(checks[owner], reused_from=owner if label != owner else None)
        for label, owner in owners.items()
    }
