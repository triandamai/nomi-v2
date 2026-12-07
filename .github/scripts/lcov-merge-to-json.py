#!/usr/bin/env python3
"""Merges sharded `cargo llvm-cov` outputs (`lcov.info` for exact line coverage + gzipped
`cargo llvm-cov report --json` for exact LLVM function coverage) into the JSON summary format
produced by `cargo llvm-cov report --json --summary-only`, so `llvm-cov-summary.py` and
`llvm-cov-check.py` match single-runner `cargo llvm-cov` exactly.

Usage: lcov-merge-to-json.py <output.json> <shards-dir>
"""

import glob
import gzip
import json
import os
import sys
from collections import defaultdict


def parse_lcov_lines(path, files):
    current = None
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            line = raw.strip()
            if line.startswith("SF:"):
                current = files[line[3:]]
            elif line == "end_of_record":
                current = None
            elif current is not None and line.startswith("DA:"):
                parts = line[3:].split(",")
                if len(parts) >= 2:
                    lineno = int(parts[0])
                    hits = int(parts[1])
                    current["lines"][lineno] = current["lines"].get(lineno, 0) + hits


def parse_llvm_json_functions(path, files):
    with gzip.open(path, "rt", encoding="utf-8") as f:
        doc = json.load(f)
    for data in doc.get("data", []):
        for fn in data.get("functions", []):
            filenames = fn.get("filenames") or []
            regions = fn.get("regions") or []
            if not filenames or not regions:
                continue
            sf = filenames[0]
            if sf not in files:
                continue
            r0 = regions[0]
            # First region's (start_line, start_col, end_line, end_col) uniquely identifies the
            # function in source across shards regardless of crate/monomorphization hashes.
            span = (r0[0], r0[1], r0[2], r0[3])
            count = fn.get("count", 0)
            prev = files[sf]["functions"].get(span, 0)
            if count > prev:
                files[sf]["functions"][span] = count
            elif span not in files[sf]["functions"]:
                files[sf]["functions"][span] = 0


def metric(covered, count):
    return {
        "count": count,
        "covered": covered,
        "percent": (100.0 * covered / count) if count else 0.0,
    }


def main():
    if len(sys.argv) != 3:
        print("Usage: lcov-merge-to-json.py <output.json> <shards-dir>", file=sys.stderr)
        sys.exit(2)

    out_path, shards_dir = sys.argv[1], sys.argv[2]
    files = defaultdict(lambda: {"lines": {}, "functions": {}})

    for p in sorted(glob.glob(os.path.join(shards_dir, "**", "lcov.info"), recursive=True)):
        parse_lcov_lines(p, files)
    for p in sorted(glob.glob(os.path.join(shards_dir, "**", "coverage.json.gz"), recursive=True)):
        parse_llvm_json_functions(p, files)

    file_entries = []
    tot_lines_cov = tot_lines_cnt = 0
    tot_fn_cov = tot_fn_cnt = 0

    for filename, data in sorted(files.items()):
        l_cnt = len(data["lines"])
        l_cov = sum(1 for h in data["lines"].values() if h > 0)
        f_cnt = len(data["functions"])
        f_cov = sum(1 for h in data["functions"].values() if h > 0)

        tot_lines_cnt += l_cnt
        tot_lines_cov += l_cov
        tot_fn_cnt += f_cnt
        tot_fn_cov += f_cov

        file_entries.append({
            "filename": filename,
            "summary": {
                "lines": metric(l_cov, l_cnt),
                "functions": metric(f_cov, f_cnt),
                "regions": metric(0, 0),
            },
        })

    report = {
        "data": [
            {
                "files": file_entries,
                "totals": {
                    "lines": metric(tot_lines_cov, tot_lines_cnt),
                    "functions": metric(tot_fn_cov, tot_fn_cnt),
                    "regions": metric(0, 0),
                },
            }
        ]
    }
    with open(out_path, "w", encoding="utf-8") as out:
        json.dump(report, out)


if __name__ == "__main__":
    main()
