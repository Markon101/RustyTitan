"""Use real Git and Cargo to check the coordinator and its failure modes."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

import shuttle


def fixture(root, n=2):
    """A tiny locked Rust library. Two individually good changes can interact."""
    (root / "src").mkdir()
    (root / "Cargo.toml").write_text(
        '[package]\nname="duet"\nversion="0.1.0"\nedition="2024"\n')
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname="duet"\nversion="0.1.0"\n')
    functions = "".join(f"pub fn note{i}() -> usize {{ 0 }}\n" for i in range(n))
    (root / "src/lib.rs").write_text(
        "// 🎶\n" + functions + "#[test] fn harmony() { assert_eq!(note0()*note1(), 0); }\n")
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "add", "."], cwd=root, check=True)
    snap = shuttle.snapshot(root)
    chunks = shuttle.index(snap, 2)
    changes = [dict(id=f"n{i}", chunk=f"src/lib.rs#note{i}", reads=[],
                    source=f"pub fn note{i}() -> usize {{ {i + 1} }}") for i in range(n)]
    return snap, chunks, dict(v=1, base=snap.base, changes=changes)


class Coordination(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.snap, self.chunks, self.plan = fixture(Path(work.name))

    def check(self, mode="preview"):
        return shuttle.run_plan(self.snap, self.chunks, self.plan, 2, mode, 2)

    def test_two_green_edits_make_a_red_join(self):
        report = self.check("each")
        self.assertFalse(report["verified"])
        self.assertEqual(report["unique_trees"], 4)
        self.assertFalse(report["stale"])
        for label in ("base", "edit.n0", "edit.n1"):
            self.assertTrue(report["checks"][label]["ok"], report)
        failure = report["checks"]["merged"]
        self.assertFalse(failure["ok"])
        self.assertEqual(failure["phase"], "all-targets")
        self.assertIn("harmony", failure["diagnostic"])
        self.assertEqual(self.snap.tree, shuttle.snapshot(self.snap.root).tree)
        self.assertTrue((Path(report["out"]) / "review.diff").exists())

    def test_identical_solo_and_joint_are_checked_once(self):
        self.plan["changes"].pop()
        report = self.check("each")
        self.assertTrue(report["verified"], report)
        self.assertEqual(report["unique_trees"], 2)
        self.assertEqual(report["checks"]["merged"]["log"], report["checks"]["edit.n0"]["log"])

    def test_renaming_a_passing_test_cannot_silently_replace_coverage(self):
        # Renaming a top-level item is already blocked by syntax checks.
        # An inline module can conceal a one-for-one test replacement.
        path = self.snap.root / "src/lib.rs"
        path.write_text("mod suite { #[test] fn harmony() {} }")
        self.snap = shuttle.snapshot(self.snap.root)
        self.chunks = shuttle.index(self.snap, 1)
        self.plan["base"] = self.snap.base
        self.plan["changes"] = [dict(id="swap", chunk="src/lib.rs#suite", reads=[],
                                      source="mod suite { #[test] fn renamed() {} }")]
        report = self.check("joined")
        self.assertFalse(report["verified"])
        self.assertTrue(report["checks"]["base"]["ok"], report)
        self.assertEqual(report["checks"]["merged"]["phase"], "evidence")
        self.assertIn("harmony", report["checks"]["merged"]["diagnostic"])

    def test_stale_and_ambiguous_edits_stop_before_cargo(self):
        a, b = self.plan["changes"]
        a["reads"] = [b["chunk"]]
        with self.assertRaisesRegex(ValueError, "reads"):
            self.check()
        a["reads"] = []
        b["chunk"] = a["chunk"]
        with self.assertRaisesRegex(ValueError, "writers"):
            self.check()
        self.plan["base"] = "old"
        with self.assertRaisesRegex(ValueError, "stale"):
            self.check()

    def test_preview_rejects_extra_items(self):
        report = self.check()
        self.assertFalse(report["verified"])
        self.plan["changes"][0]["source"] += "\nfn extra() {}"
        with self.assertRaisesRegex(ValueError, "shape"):
            self.check()

    def test_base_rechecked_after_tests(self):
        from unittest.mock import patch

        def drift(*_):
            (self.snap.root / "src/lib.rs").write_text("// concurrent edit")
            return {"base": dict(ok=True, reused_from=None),
                    "merged": dict(ok=True, reused_from=None)}

        with patch.object(shuttle, "verify", drift):
            report = self.check("joined")
        self.assertTrue(report["stale"])
        self.assertFalse(report["ok"])

    def test_independent_packets_roundtrip_and_reject_stale_peer(self):
        keys = [e["chunk"] for e in self.plan["changes"]]
        work = shuttle.dispatch(self.snap, self.chunks, keys)
        paths = [Path(work["files"][key]) for key in keys]
        for path, change in zip(paths, self.plan["changes"], strict=True):
            item = json.loads(path.read_bytes())
            item["changes"][0]["source"] = change["source"]
            path.write_text(json.dumps(item))
        plan, requested = shuttle.load_plans(paths, self.snap.base)
        focused = shuttle.index(self.snap, 4, requested)
        result = shuttle.run_plan(self.snap, focused, plan, 4, "preview", 1)
        self.assertEqual(result["changed_files"], self.check()["changed_files"])
        item["base"] = "stale"
        paths[1].write_text(json.dumps(item))
        with self.assertRaisesRegex(ValueError, "stale"):
            shuttle.load_plans(paths, self.snap.base)

    def test_busy_dependency_slot_falls_back_without_waiting(self):
        import verify_pool

        # Use a synthetic cache location to avoid polluting the real cache.
        from unittest.mock import patch
        root = self.snap.root
        with patch.object(verify_pool, "__file__", str(root / "tools/verify_pool.py")):
            with verify_pool._slot(root, root, self.snap.tree, 0, True) as (target, status):
                self.assertEqual(status, "new")
                with verify_pool._slot(root, root, self.snap.tree, 0, True) as (other, status):
                    self.assertEqual(status, "busy-private")
                    self.assertNotEqual(target, other)

    def test_utf8_ranges_and_order_independent_plan(self):
        a, b = self.plan["changes"]
        packet = shuttle.packet(self.snap, self.chunks, b["chunk"])
        self.assertEqual(packet["source"], "pub fn note1() -> usize { 0 }")
        a["source"] = a["source"].replace("{ 1 }", "{ /* 🎶 */ 100 }")
        first = self.check()["changed_files"]
        self.plan["changes"].reverse()
        self.assertEqual(first, self.check()["changed_files"])


if __name__ == "__main__":
    unittest.main()
