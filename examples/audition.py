"""One read-only audition. Run from the root with a built release CLI."""
import json
from pathlib import Path
import subprocess


def ask(child, request_id, op, **params):
    frame = json.dumps(dict(id=request_id, op=op, **params))
    print(frame, file=child.stdin, flush=True)
    reply = json.loads(child.stdout.readline())
    if reply["v"] != 1 or reply["id"] != request_id or not reply["ok"]:
        raise RuntimeError(reply)
    return reply


with subprocess.Popen(
    ["target/release/titan", "serve", "examples/moon.ti"],
    stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8"
) as titan:
    original = ask(titan, 1, "run")
    for i, name in enumerate(["twins", "waltz"], start=2):
        source = Path(f"examples/{name}.ti").read_text(encoding="utf-8")
        trial = ask(titan, i, "try", base=original["base"], source=source)["result"]
        print(name, "evaluated", trial["evaluated"])
        witness = trial["witness"]
        if witness is None:
            print("  main agrees on all 16 steps")
            continue
        print("  first difference", witness)
        trace = ask(titan, 4, "why", name="main", step=witness["step"])
        print("  base", [(row["name"], row["value"]) for row in trace["result"]["rows"]])
    final = ask(titan, 5, "run")
    if any(final[k] != original[k] for k in ("base", "result")):
        raise RuntimeError("trial changed the base")
    titan.stdin.close()
    if titan.wait(timeout=5):
        raise RuntimeError("server failed")
