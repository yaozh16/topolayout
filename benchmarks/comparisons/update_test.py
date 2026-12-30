"""Exercise benchmark publication in temporary repositories with stand-in workers."""
import csv
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

from update import update


ROOT = Path(__file__).resolve().parents[2]
SAVED = ("README.md", "docs/benchmarks.md", "benchmarks/baselines/quality.csv",
         "benchmarks/baselines/timing.csv")

# Replace the expensive engines while running the actual shell workflow and updater.
WORKER = r'''
import os
from pathlib import Path
import shutil
import sys

name = Path(sys.argv[0]).name
args = sys.argv[1:]
if name == "git":
    Path("git-call").write_text(" ".join(args))
    Path(args[-1]).mkdir(parents=True)
elif name == "cargo":
    for name in ("target/release/evaluation", "../target/release/topolayout"):
        path = Path(name)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
elif name == "python3":
    script = args[1] if args[0] == "-B" else args[0]
    if script == "benchmark.py":
        Path("worker-path").write_text(args[1])
        for name in ("quality.csv", "timing.csv"):
            shutil.copyfile(Path(os.environ["TOPO_BENCH_TEST_INPUTS"]) / name,
                            Path(args[1]) / "reports" / name)
        if os.environ.get("TOPO_BENCH_TEST_FAIL"):
            sys.exit(7)
        if os.environ.get("TOPO_BENCH_TEST_REWRITE"):
            Path("run.sh").write_text("#!/usr/bin/env bash\nexit 92\n" + "unexpected\n" * 300)
    elif script == "topology/stress.py":
        print("case,result\nexample,ok")
    elif script != "topology/report.py":
        os.execv(sys.executable, [sys.executable, *args])
'''


class PublicationTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.work = Path(directory.name)
        self.root = self.work / "fixture repo"
        for name in (*SAVED, "benchmarks/run.sh", "benchmarks/limits.sh",
                     "benchmarks/comparisons/update.py", "benchmarks/comparisons/tables.py"):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        self.inputs = self.work / "inputs"
        self.inputs.mkdir()
        for name in ("quality.csv", "timing.csv"):
            with (ROOT / "benchmarks/baselines" / name).open() as stream:
                reader = csv.DictReader(stream)
                fields = reader.fieldnames
                rows = list(reader)
            for row in rows:
                if row["engine"] != "topolayout":
                    continue
                if name == "timing.csv" and row["case"] == "tree-100-off":
                    row["p50_us"] = "1234"
                if name == "quality.csv" and row["case"] == "T16_dense":
                    row.update(crossings="23", marked_crossings="20")
            with (self.inputs / name).open("w") as stream:
                writer = csv.DictWriter(stream, fields, lineterminator="\n")
                writer.writeheader()
                writer.writerows(rows)
        tools = self.work / "tools"
        tools.mkdir()
        worker = tools / "worker"
        worker.write_text(f"#!{sys.executable}\n" + WORKER)
        worker.chmod(0o755)
        for name in ("cargo", "cc", "node", "git", "python3"):
            (tools / name).symlink_to(worker)
        self.env = {**os.environ, "PATH": f"{tools}:{os.environ['PATH']}",
                    "TOPO_BENCH_TEST_INPUTS": str(self.inputs)}
        self.env.pop("BASELINE_REV", None)
        self.env.pop("BENCH_CPU", None)

    def snapshot(self):
        return {name: (self.root / name).read_bytes() for name in SAVED}

    def run_suite(self, *args):
        return subprocess.run(["bash", str(self.root / "benchmarks/run.sh"), *args],
                              cwd=self.work, env=self.env, capture_output=True, text=True)

    def assert_updated(self):
        for name in ("quality.csv", "timing.csv"):
            self.assertEqual((self.root / "benchmarks/baselines" / name).read_bytes(),
                             (self.inputs / name).read_bytes())
        for name in ("README.md", "docs/benchmarks.md"):
            self.assertIn("| Binary tree | 100 | 99 | 1.234 |",
                          (self.root / name).read_text())
        self.assertIn("| 23 | 20 |", (self.root / "docs/benchmarks.md").read_text())

    def test_update_preserves_handwritten_content_and_is_repeatable(self):
        before = self.snapshot()
        update(self.inputs, self.root)
        self.assert_updated()
        after = self.snapshot()
        pattern = rb"(<!-- BEGIN benchmark: [^\n]+ -->).*?(<!-- END benchmark: [^\n]+ -->)"
        for name in ("README.md", "docs/benchmarks.md"):
            self.assertEqual(re.sub(pattern, rb"\1\2", before[name], flags=re.S),
                             re.sub(pattern, rb"\1\2", after[name], flags=re.S))
        update(self.inputs, self.root)
        self.assertEqual(after, self.snapshot())

    def test_incomplete_results_leave_saved_files_untouched(self):
        before = self.snapshot()
        (self.inputs / "timing.csv").unlink()
        with self.assertRaises(FileNotFoundError):
            update(self.inputs, self.root)
        self.assertEqual(before, self.snapshot())

    def test_default_run_downloads_pele_and_refreshes_saved_results(self):
        result = self.run_suite()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.root / "local/pele").is_dir())
        self.assertIn("--branch 1.13.0", (self.root / "benchmarks/git-call").read_text())
        self.assertIn("affinity list", result.stderr)
        self.assertIn("[stage 1/7]", result.stderr)
        self.assertIn("[stage 7/7] Saving results", result.stderr)
        self.assertRegex(result.stderr, r"\[\d+:\d{2}\] Completed")
        work = Path((self.root / "benchmarks/worker-path").read_text()).resolve()
        self.assertEqual(work, self.root / "target/benchmark-work")
        self.assertFalse(work.exists())
        self.assert_updated()

    def test_no_update_uses_custom_source_and_only_saves_run_outputs(self):
        before = self.snapshot()
        source = self.root / "custom pele"
        source.mkdir()
        result = self.run_suite(str(source.relative_to(self.work)), "--no-update")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse((self.root / "benchmarks/git-call").exists())
        self.assertEqual(before, self.snapshot())
        output, = (self.root / "target").glob("benchmarks.*")
        self.assertEqual((output / "timing.csv").read_bytes(),
                         (self.inputs / "timing.csv").read_bytes())

    def test_failed_measurement_does_not_publish_results(self):
        before = self.snapshot()
        self.env["TOPO_BENCH_TEST_FAIL"] = "1"
        result = self.run_suite()
        self.assertEqual(result.returncode, 7, result.stderr)
        self.assertEqual(before, self.snapshot())
        self.assertEqual(list((self.root / "target").glob("benchmarks.*")), [])
        self.assertFalse((self.root / "target/benchmark-work").exists())

    def test_running_shell_finishes_when_its_source_file_changes(self):
        self.env["TOPO_BENCH_TEST_REWRITE"] = "1"
        result = self.run_suite()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("unexpected", (self.root / "benchmarks/run.sh").read_text())
        self.assertIn("Completed", result.stderr)
        self.assert_updated()


if __name__ == "__main__":
    unittest.main()
