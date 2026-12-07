#!/usr/bin/env python3
"""Merges one or more LCOV files (from sharded `cargo llvm-cov --lcov` runs) into the JSON
summary format produced by `cargo llvm-cov report --json --summary-only`, so `llvm-cov-summary.py`
and `llvm-cov-check.py` work identically across sharded runs.

Usage: lcov-merge-to-json.py <output.json> <shard1.lcov> [<shard2.lcov> ...]
"""

import json
import sys
from collections import defaultdict


def parse_lcov(path, files):
    current = None
    name_to_line = {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            line = raw.strip()
            if line.startswith("SF:"):
                sf = line[3:]
                current = files[sf]
                name_to_line = {}
            elif line == "end_of_record":
                current = None
                name_to_line = {}
            elif current is None:
                continue
            elif line.startswith("DA:"):
                parts = line[3:].split(",")
                if len(parts) >= 2:
                    lineno = int(parts[0])
                    hits = int(parts[1])
                    current["lines"][lineno] = current["lines"].get(lineno, 0) + hits
            elif line.startswith("FN:"):
                parts = line[3:].split(",", 1)
                if len(parts) == 2:
                    lineno = int(parts[0])
                    fn_name = parts[1]
                    name_to_line[fn_name] = lineno
                    current["functions"].setdefault(lineno, 0)
            elif line.startswith("FNDA:"):
                parts = line[5:].split(",", 1)
                if len(parts) == 2:
                    hits = int(parts[0])
                    fn_name = parts[1]
                    key = name_to_line.get(fn_name, fn_name)
                    current["functions"][key] = current["functions"].get(key, 0) + hits


def metric(covered, count):
    return {
        "count": count,
        "covered": covered,
        "percent": (100.0 * covered / count) if count else 0.0,
    }


def main():
    if len(sys.argv) < 3:
        print("Usage: lcov-merge-to-json.py <output.json> <lcov1> [<lcov2> ...]", file=sys.stderr)
        sys.exit(2)

    out_path = sys.argv[1]
    lcov_paths = sys.argv[2:]
    files = defaultdict(lambda: {"lines": {}, "functions": {}})
    for p in lcov_paths:
        parse_lcov(p, files)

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
