#!/usr/bin/env python3
"""Verifier for task 22568 - tantivy intersection backward-seek bug fix.

Copies the hidden integration test into the workspace, runs it offline with
`cargo test --offline --test hidden_intersection_cases -- --test-threads=1`
and parses the per-test results.

Exit 0 = every hidden case passed. Exit 1 = otherwise.
Writes /logs/verifier/check.json when possible.
"""
import json
import os
import re
import shutil
import subprocess
import sys

WORKSPACE = os.environ.get("WORKSPACE", "/workspace")
HERE = os.path.dirname(os.path.abspath(__file__))
HIDDEN = os.path.join(HERE, "hidden_intersection_cases.rs")
REPORT = os.environ.get("REPORT", "/logs/verifier/check.json")
TOTAL = 27


def main() -> int:
    dst = os.path.join(WORKSPACE, "tests", "hidden_intersection_cases.rs")
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    shutil.copyfile(HIDDEN, dst)

    env = dict(os.environ, CARGO_NET_OFFLINE="true")
    try:
        p = subprocess.run(
            ["cargo", "test", "--offline", "--test", "hidden_intersection_cases",
             "--", "--test-threads=1"],
            cwd=WORKSPACE, env=env, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, timeout=1500)
    except subprocess.TimeoutExpired:
        print("FAIL: cargo test timed out")
        return 1
    out = p.stdout.decode("utf-8", "replace")

    passed = re.findall(r"^test (\w+) \.\.\. ok$", out, re.M)
    failed = re.findall(r"^test (\w+) \.\.\. FAILED$", out, re.M)
    m = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed;", out)
    if m:
        n_pass, n_fail = int(m.group(1)), int(m.group(2))
    else:
        n_pass, n_fail = 0, 0
        tail = out[-2000:]
        print("FAIL: no test summary found (build error?)")
        print(tail)
    print(f"hidden: {n_pass}/{n_pass + n_fail} passed"
          + (f" (expected {TOTAL})" if TOTAL else ""))
    if failed:
        print("  failed: " + ", ".join(failed[:40]))

    ok = (p.returncode == 0) and (n_fail == 0) and (n_pass == TOTAL)
    try:
        os.makedirs(os.path.dirname(REPORT), exist_ok=True)
        with open(REPORT, "w", encoding="utf-8") as f:
            json.dump({"passed": n_pass, "failed": n_fail, "total": TOTAL,
                       "failed_names": failed, "ok": ok,
                       "returncode": p.returncode}, f, indent=2)
    except OSError:
        pass
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
