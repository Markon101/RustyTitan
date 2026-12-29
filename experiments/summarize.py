"""Show median and nearest-rank p95 in microseconds for a Fireflies report."""
import json
import math
import statistics
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))


def show(name, ns, batch=1):
    us = sorted(v / batch / 1000 for v in ns)
    print(f"{name:18} {statistics.median(us):10.3f} {us[math.ceil(.95 * len(us))-1]:10.3f}")


print("microseconds           median        p95")
show("spawn", data["spawn_ns"])
for op, times in data["roundtrip_ns"].items():
    show(op, times)
for row in data["rust"]:
    for mode in ("cached", "fresh"):
        show(row["label"] + " " + mode, row[mode + "_ns"], row["batch"])
print("server first us", data["first_server_ns"] / 1000)
print("request/reply bytes", data["wire_bytes"])
for name in ("server_samples", "rust_samples"):
    samples = data[name]
    print(name, len(samples))
    for key in ("cpu", "Cpus_allowed_list", "cgroups", "VmRSS", "VmHWM"):
        print(key, sorted({str(s[key]) for s in samples}))
print(data["start"], data["end"])
