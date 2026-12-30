"""Check progress around measurements while preserving CSV and worker outputs."""
from contextlib import redirect_stderr, redirect_stdout
import csv
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import benchmark
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "topology"))
import stress


class ProgressTests(unittest.TestCase):
    def test_timing_reports_each_worker_and_keeps_csv_records(self):
        stderr, stdout = io.StringIO(), io.StringIO()
        jobs = [("tree", "10", "off"), ("socket_fanin", "44", "auto")]
        graph = json.dumps({"sizes": [[96, 40], [96, 40]], "pairs": [[0, 1]]}).encode()

        def measure(work, engine, args, source, data, warmups):
            # The caller must announce a worker before that worker starts.
            last = stderr.getvalue().splitlines()[-1]
            self.assertIn(f"{'-'.join(args)} | {engine} | round", last)
            self.assertIn("+ samples 21", last)
            rows = [[100] * 21, [1000] * 21, [100] * 21]
            return [1], [[], rows[1], []] if engine == "pele" else rows

        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            with (redirect_stderr(stderr), redirect_stdout(stdout),
                  patch.object(benchmark, "workloads", return_value=iter(jobs)),
                  patch.object(benchmark, "invoke", return_value=graph),
                  patch.object(benchmark, "measure_block", side_effect=measure),
                  patch.object(benchmark, "sample_lines", return_value=[[1], [1, 10, 4]])):
                benchmark.cases(work, work, "pele")
            with (work / "timing.csv").open() as stream:
                rows = list(csv.DictReader(stream))
            self.assertEqual(len(rows), 6)
            self.assertEqual([row["p50_us"] for row in rows],
                             ["1.00", "1.00", "1.00", "1.00", "N/A", "1.00"])
            with (work / "samples.csv").open() as stream:
                self.assertEqual(len(list(csv.DictReader(stream))), 210)
        self.assertEqual(stdout.getvalue(), "")
        self.assertIn("[timing 1/2] tree-10-off | completed", stderr.getvalue())
        self.assertIn("[timing 2/2] socket_fanin-44-auto | completed", stderr.getvalue())
        self.assertIn("| round 2/2 |", stderr.getvalue())

    def test_stress_progress_stays_out_of_stdout_csv(self):
        stderr, stdout = io.StringIO(), io.StringIO()
        document = {"nodes": [{"id": "one"}], "edges": []}
        geometry = {"nodes": [{"id": "one"}], "edges": [], "view": {"origins": {
            "nodes": [[0]], "edges": [], "internal_edges": [[]], "edge_map": []}}}
        with (redirect_stderr(stderr), redirect_stdout(stdout),
              patch.object(stress, "machine", return_value=document),
              patch.object(stress, "resources", return_value=document),
              patch.object(stress, "membership", return_value=document),
              patch.object(stress, "aggregate", return_value=document),
              patch.object(stress, "compute", return_value=geometry)):
            stress.main(Path("worker"))
        rows = list(csv.DictReader(io.StringIO(stdout.getvalue())))
        self.assertEqual([row["case"] for row in rows],
                         ["compound", "shared", "metrics", "membership", "aggregation"])
        self.assertEqual({row["nodes"] for row in rows}, {"1"})
        self.assertIn("[stress 5/5] aggregation | completed", stderr.getvalue())


if __name__ == "__main__":
    unittest.main()
