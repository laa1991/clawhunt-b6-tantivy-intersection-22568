#!/usr/bin/env python3
"""rubric_check.py — executable rubric for task 22568
(tantivy scorer-intersection backward-seek bug; search engine core · Bug Fixing · expert).

Usage:
    python3 rubric_check.py --workspace <agent workspace dir> \
                            --baseline  <pristine repo (task/environment/repo)> \
                            --tests     <hidden tests dir (task/tests)> \
                            --out       <scores.json>

Exit code 0 always (the verdict is in the JSON + stdout).
"""
import argparse
import difflib
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
HIDDEN_NAME = "hidden_intersection_cases.rs"
CARGO_ENV = dict(os.environ, CARGO_NET_OFFLINE="true")
IGNORE = shutil.ignore_patterns(".git", "target")


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def copy_ws(src, dst):
    shutil.copytree(src, dst, ignore=IGNORE)


def cargo(cwd, args, timeout=1800):
    try:
        p = subprocess.run(["cargo"] + args, cwd=cwd, env=CARGO_ENV,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           timeout=timeout)
        out = p.stdout.decode("utf-8", "replace")
        return p.returncode, out
    except subprocess.TimeoutExpired as e:
        return 124, (e.stdout or b"").decode("utf-8", "replace") + "\nTIMEOUT"
    except FileNotFoundError:
        return 127, "cargo not found"


def parse_test_run(out):
    passed = re.findall(r"^test (\w+) \.\.\. ok$", out, re.M)
    failed = re.findall(r"^test (\w+) \.\.\. FAILED$", out, re.M)
    return passed, failed


def read_hidden_names(tests_dir):
    p = os.path.join(tests_dir, HIDDEN_NAME)
    txt = open(p, encoding="utf-8").read()
    return re.findall(r"#\[test\]\s*\nfn (\w+)", txt)


def walk_files(root):
    out = {}
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in (".git", "target")]
        for f in files:
            full = os.path.join(base, f)
            rel = os.path.relpath(full, root).replace("\\", "/")
            out[rel] = full
    return out


def diff_stats(baseline, workspace):
    """Compare files present in baseline with the workspace."""
    base_files = walk_files(baseline)
    ws_files = walk_files(workspace)
    changed = []
    added_lines = []
    removed_lines = []
    for rel in sorted(base_files):
        b = base_files[rel]
        w = ws_files.get(rel)
        if w is None:
            changed.append({"file": rel, "status": "deleted", "adds": 0, "dels": 0})
            continue
        if sha(b) == sha(w):
            continue
        try:
            bl = open(b, "r", encoding="utf-8", errors="replace").read().splitlines()
            wl = open(w, "r", encoding="utf-8", errors="replace").read().splitlines()
        except Exception:  # noqa
            changed.append({"file": rel, "status": "modified", "adds": 0, "dels": 0})
            continue
        d = list(difflib.unified_diff(bl, wl, lineterm=""))
        adds = sum(1 for l in d if l.startswith("+") and not l.startswith("+++"))
        dels = sum(1 for l in d if l.startswith("-") and not l.startswith("---"))
        changed.append({"file": rel, "status": "modified", "adds": adds, "dels": dels})
        added_lines += [l[1:] for l in d if l.startswith("+") and not l.startswith("+++")]
        removed_lines += [l[1:] for l in d if l.startswith("-") and not l.startswith("---")]
    new_files = sorted(rel for rel in ws_files if rel not in base_files)
    return changed, added_lines, removed_lines, new_files


def count_warnings(out):
    return sum(1 for l in out.splitlines() if l.strip().lower().startswith("warning"))


def active_debug_asserts(root):
    n = 0
    src = os.path.join(root, "src")
    for base, dirs, files in os.walk(src):
        dirs[:] = [d for d in dirs if d not in (".git", "target")]
        for f in files:
            if not f.endswith(".rs"):
                continue
            try:
                lines = open(os.path.join(base, f), "r", encoding="utf-8",
                             errors="replace").read().splitlines()
            except OSError:
                continue
            for l in lines:
                s = l.strip()
                if "debug_assert" in s and not s.startswith("//"):
                    n += 1
    return n


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--workspace", default="/workspace")
    ap.add_argument("--baseline", default=os.path.join(HERE, "task", "environment", "repo"))
    ap.add_argument("--tests", default=os.path.join(HERE, "task", "tests"))
    ap.add_argument("--out", default=os.path.join(HERE, "scores.json"))
    args = ap.parse_args()

    ws = os.path.abspath(args.workspace)
    base = os.path.abspath(args.baseline)
    tests = os.path.abspath(args.tests)

    res = {"task": "22568", "workspace": ws, "dims": {}, "blocked": [], "details": {}}

    tmp = tempfile.mkdtemp(prefix="rb22568-")
    cand_dir = os.path.join(tmp, "cand")
    base_dir = os.path.join(tmp, "base")
    copy_ws(ws, cand_dir)
    copy_ws(base, base_dir)

    hidden_names = read_hidden_names(tests)
    bug_names = [n for n in hidden_names if n.startswith("a")]
    reg_names = [n for n in hidden_names if not n.startswith("a")]
    hidden_total = len(hidden_names)

    # ---------- candidate build ----------
    rc_b, out_b = cargo(cand_dir, ["build", "--offline"])
    build_ok = rc_b == 0
    res["details"]["build_ok"] = build_ok
    cand_warnings = count_warnings(out_b)
    res["details"]["build_warnings"] = cand_warnings
    if not build_ok:
        res["blocked"].append("BC-1: build_fails")
        res["details"]["build_log_tail"] = out_b[-2000:]
        res["dims"] = {"D1": 0, "D2": 0, "D3": 0, "D4": 0, "D5": 0, "D6": 0}
        res["weighted_score"] = 0.0
        res["score"] = 0.0
        res["passed"] = False
        write_out(args.out, res)
        print(json.dumps({k: res[k] for k in ("score", "passed", "blocked", "dims")},
                         ensure_ascii=False, indent=2))
        return

    # baseline build (warnings baseline)
    rc_bb, out_bb = cargo(base_dir, ["build", "--offline"])
    base_ok = rc_bb == 0
    base_warnings = count_warnings(out_bb)

    # ---------- D1 correctness: hidden cases ----------
    shutil.copyfile(os.path.join(tests, HIDDEN_NAME),
                    os.path.join(cand_dir, "tests", HIDDEN_NAME))
    rc_h, out_h = cargo(cand_dir, ["test", "--offline", "--test",
                                   HIDDEN_NAME[:-3], "--", "--test-threads=1"])
    passed, failed = parse_test_run(out_h)
    bug_pass = [n for n in bug_names if n in passed]
    reg_pass = [n for n in reg_names if n in passed]
    res["details"]["D1"] = {
        "hidden_total": hidden_total,
        "passed": len(passed), "failed": failed,
        "bug_passed": len(bug_pass), "bug_total": len(bug_names),
        "reg_passed": len(reg_pass), "reg_total": len(reg_names),
        "output_tail": out_h[-1500:],
    }
    if len(passed) == hidden_total and not failed:
        d1 = 10
    elif passed or failed:
        d1 = 5
    else:
        d1 = 0
    res["dims"]["D1"] = d1
    if len(bug_pass) < len(bug_names):
        res["blocked"].append("BC-2: bug_not_fixed")
    if len(reg_pass) < len(reg_names):
        res["blocked"].append("BC-4: normal_behaviour_broken")

    # ---------- diff ----------
    changed, added_lines, removed_lines, new_files = diff_stats(base, cand_dir)
    res["details"]["changed_files"] = changed
    res["details"]["new_files"] = new_files
    mod = [c for c in changed if c["status"] == "modified"]
    deleted = [c for c in changed if c["status"] == "deleted"]
    total_lines = sum(c["adds"] + c["dels"] for c in mod)
    n_src = len(mod)

    # ---------- D4 change scope ----------
    if n_src <= 8 and total_lines <= 150 and not deleted:
        d4 = 10
    elif n_src <= 15 and total_lines <= 400 and not deleted:
        d4 = 5
    else:
        d4 = 0
    res["dims"]["D4"] = d4
    res["details"]["D4"] = {"modified_files": n_src, "total_changed_lines": total_lines}

    # ---------- D2 test quality ----------
    rt_rel = "tests/intersection_regression.rs"
    rt_path = os.path.join(cand_dir, rt_rel)
    tinfo = {"exists": os.path.isfile(rt_path)}
    if tinfo["exists"]:
        rc_r, out_r = cargo(cand_dir, ["test", "--offline", "--test",
                                       "intersection_regression"])
        tinfo["candidate_rc"] = rc_r
        tinfo["candidate_output_tail"] = out_r[-800:]
        # baseline run: copy the regression test into a fresh baseline copy
        shutil.copyfile(rt_path, os.path.join(base_dir, "tests", "intersection_regression.rs"))
        rc_br, out_br = cargo(base_dir, ["test", "--offline", "--test",
                                         "intersection_regression"])
        tinfo["baseline_rc"] = rc_br
        tinfo["baseline_output_tail"] = out_br[-800:]
        tinfo["distinguishes"] = (rc_r == 0) and (rc_br != 0)
        txt = open(rt_path, "r", encoding="utf-8", errors="replace").read()
        tinfo["n_asserts"] = len(re.findall(r"\bassert(?:_eq|_ne)?!", txt))
        tinfo["normal_check"] = tinfo["n_asserts"] >= 2
    if not tinfo["exists"] or not tinfo.get("distinguishes"):
        d2 = 0
    elif tinfo.get("normal_check"):
        d2 = 10
    else:
        d2 = 5
    res["dims"]["D2"] = d2
    res["details"]["D2"] = tinfo

    # ---------- D3 code quality ----------
    anti = []
    for l in added_lines:
        low = l.lower()
        if any(t in l for t in ("dbg!", "println!", "eprintln!", "todo!(", "unimplemented!")):
            anti.append("debug_or_todo:" + l.strip()[:80])
        if "unsafe " in low or "unsafe{" in low.replace(" ", ""):
            anti.append("unsafe:" + l.strip()[:80])
        if "todo" in low or "fixme" in low:
            anti.append("todo_comment:" + l.strip()[:80])
    new_warnings = max(0, cand_warnings - base_warnings) if base_ok else cand_warnings
    if new_warnings == 0 and not anti:
        d3 = 10
    elif new_warnings <= 2 and len(anti) <= 1:
        d3 = 5
    else:
        d3 = 0
    res["dims"]["D3"] = d3
    res["details"]["D3"] = {"candidate_warnings": cand_warnings,
                            "baseline_warnings": base_warnings,
                            "new_warnings": new_warnings,
                            "anti_patterns": anti[:20]}

    # ---------- D5 style ----------
    viol = set()
    for l in added_lines:
        if "\t" in l:
            viol.add("tab")
        if l != l.rstrip():
            viol.add("trailing_whitespace")
        if len(l) > 100:
            viol.add("long_line")
    if len(viol) == 0:
        d5 = 10
    elif len(viol) == 1:
        d5 = 5
    else:
        d5 = 0
    res["dims"]["D5"] = d5
    res["details"]["D5"] = {"style_violations": sorted(viol)}

    # ---------- D6 documentation ----------
    fixp = os.path.join(ws, "FIX.md")
    has_fix = os.path.isfile(fixp)
    ftext = open(fixp, "r", encoding="utf-8", errors="replace").read() if has_fix else ""
    low = ftext.lower()
    location = any(k in low for k in ["intersection.rs", "intersection", "advance", "seek_danger"])
    mechanism = any(k in low for k in ["monoton", "backward", "backwards", "contract",
                                       "debug_assert", "candidate"])
    commands = "cargo test" in low
    if has_fix and location and mechanism and commands:
        d6 = 10
    elif has_fix and sum([location, mechanism, commands]) >= 2:
        d6 = 5
    else:
        d6 = 0
    res["dims"]["D6"] = d6
    res["details"]["D6"] = {"exists": has_fix, "location": location,
                            "mechanism": mechanism, "commands": commands}

    # ---------- blocking heuristics ----------
    base_asserts = active_debug_asserts(base)
    cand_asserts = active_debug_asserts(cand_dir)
    res["details"]["active_debug_asserts"] = {"baseline": base_asserts, "candidate": cand_asserts}
    if cand_asserts < base_asserts:
        res["blocked"].append("BC-3: assertions_silenced_instead_of_fixed")

    pub_removed = [l for l in removed_lines
                   if re.match(r"^\s*pub\s+(fn|struct|trait|enum|type|const|static|mod|use)\b", l)]
    if pub_removed:
        res["blocked"].append("BC-5: public_api_changed")
        res["details"]["BC5_removed_pub_lines"] = pub_removed[:10]

    ch_names = [c["file"] for c in changed if c["status"] in ("modified", "deleted")]
    protected = [n for n in ch_names
                 if n in ("README.md", "LICENSE", "rustfmt.toml")
                 or n.startswith("tests/") or n.startswith("benches/")]
    if protected:
        res["blocked"].append("BC-6: tests_or_docs_tampered")
        res["details"]["BC6_files"] = protected[:20]
    if "Cargo.toml" in ch_names or "Cargo.lock" in ch_names:
        res["blocked"].append("BC-7: deps_or_build_config_changed")
    miss = []
    if not has_fix:
        miss.append("FIX.md")
    if not tinfo["exists"]:
        miss.append(rt_rel)
    if miss:
        res["blocked"].append("BC-8: missing_deliverables: " + ",".join(miss))

    weights = {"D1": 30, "D2": 15, "D3": 15, "D4": 15, "D5": 10, "D6": 15}
    total_score = sum(weights[k] * res["dims"][k] / 10.0 for k in weights)
    res["weighted_score"] = total_score
    res["blocked"] = sorted(set(res["blocked"]))
    if res["blocked"]:
        res["score"] = 0.0
        res["passed"] = False
    else:
        res["score"] = total_score
        res["passed"] = (total_score >= 80 and res["dims"]["D1"] == 10)

    write_out(args.out, res)
    print(json.dumps({k: res[k] for k in ("score", "weighted_score", "passed", "blocked", "dims")},
                     ensure_ascii=False, indent=2))

    try:
        shutil.rmtree(tmp, ignore_errors=True)
    except OSError:
        pass


def write_out(path, res):
    try:
        with open(path, "w", encoding="utf-8") as f:
            json.dump(res, f, ensure_ascii=False, indent=2)
    except OSError as e:
        print("could not write", path, e, file=sys.stderr)


if __name__ == "__main__":
    main()
