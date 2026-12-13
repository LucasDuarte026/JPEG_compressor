"""Independent Stage 5 benchmark & doc-parity verification tests."""

import csv
import json
import statistics
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
CSV_PATH = REPO_ROOT / "benchmarks" / "results" / "benchmark_100.csv"
SUMMARY_PATH = REPO_ROOT / "benchmarks" / "results" / "summary.json"
SVG_PATHS = [
    REPO_ROOT / "docs" / "benchmarks" / "latency_distribution.svg",
    REPO_ROOT / "docs" / "benchmarks" / "speedup_and_ablation.svg",
    REPO_ROOT / "docs" / "benchmarks" / "rate_distortion_psnr.svg",
]
DOC_PATHS = [
    REPO_ROOT / "README.md",
    REPO_ROOT / "docs" / "benchmark_report.md",
    REPO_ROOT / "rust_compressor" / "docs" / "performance_analysis.md",
]


class TestBenchmarkPipeline(unittest.TestCase):
    def test_benchmark_100_csv_rows_and_strata(self) -> None:
        self.assertTrue(CSV_PATH.is_file(), f"Missing {CSV_PATH}")
        with CSV_PATH.open(newline="", encoding="utf-8") as fh:
            rows = list(csv.DictReader(fh))

        self.assertEqual(len(rows), 100, f"Expected 100 rows, got {len(rows)}")
        expected_images = [f"img_{i:03d}.bmp" for i in range(1, 101)]
        self.assertEqual([row["image"] for row in rows], expected_images)

        strata_counts: dict[str, int] = {}
        for row in rows:
            stratum = row["stratum"]
            strata_counts[stratum] = strata_counts.get(stratum, 0) + 1
            self.assertGreater(float(row["c_ms"]), 0.0)
            self.assertGreater(float(row["rust_ms"]), 0.0)
            self.assertGreater(float(row["speedup"]), 0.0)
            self.assertGreater(int(row["c_bin_bytes"]), 32)
            self.assertGreater(int(row["rust_jpg_bytes"]), 100)

        self.assertEqual(strata_counts, {"small": 34, "medium": 33, "large": 33})

    def test_summary_json_schema_and_csv_median_parity(self) -> None:
        self.assertTrue(SUMMARY_PATH.is_file(), f"Missing {SUMMARY_PATH}")
        summary = json.loads(SUMMARY_PATH.read_text(encoding="utf-8"))
        overall = summary["overall"]

        dist_keys = {"mean", "std", "min", "p25", "p50", "p75", "iqr", "p95", "p99", "max"}
        for metric in ("c_ms", "rust_ms", "speedup"):
            self.assertEqual(overall[metric]["n"], 100)
            self.assertTrue(dist_keys.issubset(overall[metric].keys()))

        self.assertIn("speedup_geometric_mean", overall)
        self.assertIn("speedup_bootstrap_ci95", overall)

        with CSV_PATH.open(newline="", encoding="utf-8") as fh:
            speedups = [float(row["speedup"]) for row in csv.DictReader(fh)]

        csv_median = statistics.median(speedups)
        self.assertLess(abs(csv_median - overall["speedup"]["p50"]), 1e-3)

    def test_benchmark_svgs_exist_and_are_valid_xml(self) -> None:
        for svg_path in SVG_PATHS:
            self.assertTrue(svg_path.is_file(), f"Missing {svg_path}")
            content = svg_path.read_text(encoding="utf-8")
            self.assertGreater(svg_path.stat().st_size, 1000)
            self.assertIn("<svg", content)
            self.assertIn("</svg>", content)
            ET.parse(svg_path)

    def test_docs_numeric_parity_with_summary_json(self) -> None:
        summary = json.loads(SUMMARY_PATH.read_text(encoding="utf-8"))
        overall = summary["overall"]

        c_p50 = f"{overall['c_ms']['p50']:.2f}"
        rust_p50 = f"{overall['rust_ms']['p50']:.2f}"
        speedup_p50 = f"{overall['speedup']['p50']:.2f}x"
        geomean = f"{overall['speedup_geometric_mean']:.2f}x"

        for doc_path in DOC_PATHS:
            self.assertTrue(doc_path.is_file(), f"Missing {doc_path}")
            text = doc_path.read_text(encoding="utf-8")
            for token, label in (
                (c_p50, "overall C median ms"),
                (rust_p50, "overall Rust median ms"),
                (speedup_p50, "overall median speedup"),
                (geomean, "geometric mean speedup"),
            ):
                self.assertIn(token, text, f"{doc_path.name} missing {label} ({token})")


if __name__ == "__main__":
    unittest.main()
