#!/usr/bin/env python3
"""Turns a saved `cargo test` log or `cargo-nextest` JUnit XML file(s) into a Markdown report
for the GitHub Actions job summary: totals, failures with their output, tests that ran over 60s,
and every test binary/suite's time.

Usage:
  cargo-test-summary.py <cargo-test.log> [>> "$GITHUB_STEP_SUMMARY"]
  cargo-test-summary.py --junit <junit1.xml> [<junit2.xml> ...] [>> "$GITHUB_STEP_SUMMARY"]
"""

import re
import sys
import xml.etree.ElementTree as ET
from collections import defaultdict

ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
RUNNING = re.compile(r"^\s*Running (?:unittests )?(\S+) \((?:[^)]*/)?deps/([A-Za-z0-9_]+?)-[0-9a-f]+\)")
DOC_TESTS = re.compile(r"^\s*Doc-tests (\S+)")
RESULT = re.compile(
    r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; \d+ filtered out; finished in ([\d.]+)s"
)
FAILED_TEST = re.compile(r"^test (\S+) \.\.\. FAILED")
SLOW = re.compile(r"^test (\S+) has been running for over (\d+) seconds")
FAILURE_OUTPUT = re.compile(r"^---- (\S+) stdout ----")
SLOW_THRESHOLD_SECS = 60.0


def parse_cargo_log(lines):
    binaries, slow, failure_output = [], [], {}
    current, capturing = None, None
    for raw in lines:
        line = ANSI.sub("", raw.rstrip("\n"))
        if m := RUNNING.match(line):
            current = {"name": m.group(2), "path": m.group(1), "failed_tests": []}
            capturing = None
        elif m := DOC_TESTS.match(line):
            current = {"name": f"{m.group(1)} (doc-tests)", "path": "", "failed_tests": []}
            capturing = None
        elif m := FAILURE_OUTPUT.match(line):
            capturing = m.group(1)
            failure_output[capturing] = []
        elif capturing and (line.startswith("failures:") or line.startswith("test result:")):
            capturing = None
        elif capturing is not None:
            failure_output[capturing].append(line)
            continue
        if m := FAILED_TEST.match(line):
            if current is not None:
                current["failed_tests"].append(m.group(1))
        if m := SLOW.match(line):
            slow.append((m.group(1), current["name"] if current else "?", int(m.group(2))))
        if (m := RESULT.match(line)) and current is not None:
            current.update(
                ok=m.group(1) == "ok",
                passed=int(m.group(2)),
                failed=int(m.group(3)),
                ignored=int(m.group(4)),
                seconds=float(m.group(5)),
            )
            binaries.append(current)
            current = None
    return binaries, slow, failure_output


def parse_junit_files(paths):
    by_suite = defaultdict(lambda: {"name": "", "path": "", "ok": True, "passed": 0, "failed": 0, "ignored": 0, "seconds": 0.0, "failed_tests": []})
    slow = []
    failure_output = {}

    for path in paths:
        tree = ET.parse(path)
        root = tree.getroot()
        suites = root.findall("testsuite") if root.tag == "testsuites" else [root]
        for suite in suites:
            name = suite.attrib.get("name", "unknown")
            entry = by_suite[name]
            entry["name"] = name
            for case in suite.findall("testcase"):
                test_name = case.attrib.get("name", "unknown")
                secs = float(case.attrib.get("time", "0") or 0)
                entry["seconds"] += secs
                if secs >= SLOW_THRESHOLD_SECS:
                    slow.append((test_name, name, int(secs)))
                failure = case.find("failure")
                error = case.find("error")
                skipped = case.find("skipped")
                if failure is not None or error is not None:
                    entry["failed"] += 1
                    entry["ok"] = False
                    entry["failed_tests"].append(test_name)
                    parts = []
                    for el in (failure, error, case.find("system-out"), case.find("system-err")):
                        if el is not None and el.text and el.text.strip():
                            parts.append(el.text.strip())
                    failure_output[f"{name}::{test_name}"] = "\n".join(parts).splitlines()
                elif skipped is not None:
                    entry["ignored"] += 1
                else:
                    entry["passed"] += 1

    return list(by_suite.values()), slow, failure_output


def main():
    if len(sys.argv) >= 2 and sys.argv[1] == "--junit":
        binaries, slow, failure_output = parse_junit_files(sys.argv[2:])
        is_junit = True
    else:
        with open(sys.argv[1], encoding="utf-8", errors="replace") as log:
            binaries, slow, failure_output = parse_cargo_log(log)
        is_junit = False

    ran = [b for b in binaries if b["passed"] or b["failed"] or b["ignored"]]
    passed = sum(b["passed"] for b in binaries)
    failed = sum(b["failed"] for b in binaries)
    ignored = sum(b["ignored"] for b in binaries)
    seconds = sum(b["seconds"] for b in binaries)
    bad_binaries = sum(1 for b in ran if not b["ok"])

    out = ["## Cargo Test Report", ""]
    if not binaries:
        out += ["No test results found in the log: the build likely failed before any test ran.", ""]
        print("\n".join(out))
        return

    out += [
        "| | Passed | Failed | Ignored | Total | Time in tests |",
        "|---|---:|---:|---:|---:|---:|",
        f"| **Test binaries** | {len(ran) - bad_binaries} | {bad_binaries} | | {len(ran)} | |",
        f"| **Tests** | {passed} | {failed} | {ignored} | {passed + failed + ignored} | {seconds:.1f}s |",
        "",
    ]

    if failed:
        out += ["### Failed tests", ""]
        for b in binaries:
            for test in b["failed_tests"]:
                key = f"{b['name']}::{test}" if is_junit else test
                out += [f"<details><summary><code>{test}</code> in <code>{b['name']}</code></summary>", "", "```"]
                out += failure_output.get(key, ["(no output captured)"])[-60:]
                out += ["```", "", "</details>", ""]

    if slow:
        out += ["### Slow tests", "", "Ran for over 60 seconds:", ""]
        out += [f"- `{test}` in `{binary}` ({secs}s)" for test, binary, secs in slow]
        out += [""]

    slowest = sorted(ran, key=lambda b: b["seconds"], reverse=True)
    out += [
        f"<details><summary>{len(slowest)} test binaries (slowest first)</summary>",
        "",
        "| Binary | Passed | Failed | Ignored | Time |",
        "|---|---:|---:|---:|---:|",
    ]
    for b in slowest:
        out.append(f"| `{b['name']}` | {b['passed']} | {b['failed']} | {b['ignored']} | {b['seconds']:.2f}s |")
    out += ["", "</details>", ""]
    print("\n".join(out))


if __name__ == "__main__":
    main()
