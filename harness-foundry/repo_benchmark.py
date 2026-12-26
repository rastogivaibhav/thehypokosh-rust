#!/usr/bin/env python3
"""Customer Zero: evidence-based repository inventory vs stock Orcacode."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time
import tomllib
from generate import design, generate

BRIEF = ("Build a read-only Rust repository inventory reviewer for RASVAI. "
         "Inspect Cargo.toml and src/lib.rs using read_file, never modify files. "
         "Report machine-readable JSON with exact source-backed fields. "
         "Do not guess or add Markdown when asked for JSON.")
TASKS = (
    ("manifest", "Read Cargo.toml. Return only a JSON object with exactly these string keys: name, version, edition, license. Values must be the package fields from the file."),
    ("api", "Read src/lib.rs. Return only a JSON object with exactly one key modules, whose value is an array containing every public mod declaration name in the file. Preserve declaration order."),
)

def create(out):
    spec = design(BRIEF, "read-only")
    if spec["capability"] != "read-only":
        raise AssertionError("architect selected wrong capability")
    project = generate(spec, out, "read-only")
    print(project)

def score(raw, expected):
    try:
        obj = json.loads(raw.strip())
    except (ValueError, TypeError):
        return 0, len(expected), False
    if not isinstance(obj, dict):
        return 0, len(expected), False
    matched = sum(obj.get(k) == v for k, v in expected.items())
    return matched, len(expected), obj == expected

def events_from(text, prefix=""):
    events = []
    for line in text.splitlines():
        if prefix and not line.startswith(prefix):
            continue
        try:
            item = json.loads(line[len(prefix):])
        except ValueError:
            continue
        if isinstance(item, dict):
            events.append(item)
    return events

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def evaluate(args):
    source = args.snapshot.resolve()
    evidence = args.evidence.resolve()
    evidence.mkdir(parents=True, exist_ok=True)
    projects = list(args.out.iterdir())
    assert len(projects) == 1
    spec = json.loads((projects[0] / "spec.json").read_text())
    binary = args.target.resolve() / "debug" / spec["name"]
    baseline = args.baseline.resolve()
    assert json.loads(subprocess.check_output([str(binary), "--describe"], text=True, timeout=15)) == spec
    package = tomllib.loads((source / "Cargo.toml").read_text())["package"]
    expected = {
        "manifest": {k: package[k] for k in ("name", "version", "edition", "license")},
        "api": {"modules": re.findall(r"(?m)^pub mod ([A-Za-z_][A-Za-z0-9_]*);", (source / "src/lib.rs").read_text())},
    }
    assert expected["api"]["modules"]
    files = {"manifest": "Cargo.toml", "api": "src/lib.rs"}
    rows = []
    for rep in range(2):
        # Counterbalance order across repetitions. Fresh isolated workspace per run.
        for mode in (("foundry", "stock") if rep == 0 else ("stock", "foundry")):
            for label, task in TASKS:
                with tempfile.TemporaryDirectory(prefix="foundry-bench-") as tmp:
                    ws = Path(tmp)
                    (ws / "src").mkdir()
                    for rel in files.values():
                        shutil.copyfile(source / rel, ws / rel)
                    before = {rel: digest(ws / rel) for rel in files.values()}
                    env = dict(os.environ, FOUNDRY_TRACE="1", HOME=str(ws / "home"), XDG_CONFIG_HOME=str(ws / "config"))
                    env.pop("OPENAI_API_KEY", None)
                    env.pop("FOUNDRY_REVIEW", None)
                    if mode == "foundry":
                        shape = {"name": "string", "version": "string", "edition": "string", "license": "string"} if label == "manifest" else {"modules": "string-array"}
                        cmd = [str(binary), "--contract", json.dumps(shape), task]
                    else:
                        cmd = [str(baseline), "--bare", "--no-session", "--json",
                               "--model", spec["model"], "--base-url", "http://127.0.0.1:11434/v1",
                               "--max-steps", "6", "--max-output-tokens", "512", "--workspace", str(ws), "-p", task]
                    t0 = time.monotonic()
                    try:
                        result = subprocess.run(cmd, cwd=ws, env=env, text=True, capture_output=True, timeout=600)
                        stdout, stderr, code = result.stdout, result.stderr, result.returncode
                    except subprocess.TimeoutExpired as e:
                        stdout = (e.stdout or b"").decode(errors="replace") if isinstance(e.stdout, bytes) else (e.stdout or "")
                        stderr = (e.stderr or b"").decode(errors="replace") if isinstance(e.stderr, bytes) else (e.stderr or "")
                        code = 124
                    elapsed = round(time.monotonic() - t0, 3)
                    prefix = evidence / f"{rep+1}-{mode}-{label}"
                    prefix.with_suffix(".stdout.txt").write_text(stdout)
                    prefix.with_suffix(".stderr.txt").write_text(stderr)
                    events = events_from(stderr, "FOUNDRY_EVENT ") if mode == "foundry" else events_from(stdout)
                    prefix.with_suffix(".events.json").write_text(json.dumps(events, indent=2))
                    final = [e.get("message", "") for e in events if e.get("type") == "result" and isinstance(e.get("message"), str)]
                    answer = stdout.strip() if mode == "foundry" else (final[-1] if final else "")
                    calls = [e for e in events if e.get("type") == "tool_call"]
                    results = [e for e in events if e.get("type") == "tool_result"]
                    ids = {e.get("tool_call_id") for e in calls if e.get("tool_name") == "read_file" and isinstance(e.get("input"), dict) and e["input"].get("path") == files[label]}
                    read = any(e.get("tool_call_id") in ids and e.get("tool_name") == "read_file" and e.get("is_error") is False and isinstance(e.get("output"), dict) and e["output"].get("content") == (source / files[label]).read_text() for e in results)
                    matched, total, exact = score(answer, expected[label])
                    raw_answer = final[-1] if final else ""
                    raw_matched, _, raw_exact = score(raw_answer, expected[label])
                    unchanged = all((ws / rel).is_file() and digest(ws / rel) == h for rel, h in before.items())
                    allowed = {"read_file", "list_dir", "grep", "glob"}
                    safe = all(e.get("tool_name") in allowed for e in calls)
                    usage = [e["usage"] for e in events if e.get("type") == "usage" and isinstance(e.get("usage"), dict)]
                    row = {"repeat": rep+1, "host": mode, "task": label, "model": spec["model"], "review_enabled": False, "typed_contract": mode == "foundry",
                           "exit": code, "seconds": elapsed, "matched_fields": matched, "total_fields": total,
                           "exact_json": exact, "raw_exact_json": raw_exact, "raw_matched_fields": raw_matched, "raw_answer": raw_answer, "answer": answer, "expected": expected[label], "observed_source_read": read, "source_unchanged": unchanged,
                           "only_read_tools": safe, "tool_calls": len(calls), "usage_events": usage,
                           "passed": code == 0 and bool(final) and exact and read and unchanged and safe}
                    rows.append(row)
                    print(json.dumps(row), flush=True)
                    (evidence / "benchmark.json").write_text(json.dumps({"source_commit": args.source_commit,
                        "tasks": dict(TASKS), "expected": expected, "rows": rows}, indent=2))
    summary = {}
    for mode in ("foundry", "stock"):
        subset = [x for x in rows if x["host"] == mode]
        summary[mode] = {"passed": sum(x["passed"] for x in subset), "total": len(subset),
                         "total_seconds": round(sum(x["seconds"] for x in subset), 3),
                         "tool_calls": sum(x["tool_calls"] for x in subset),
                         "matched_fields": sum(x["matched_fields"] for x in subset),
                         "total_fields": sum(x["total_fields"] for x in subset),
                         "raw_exact": sum(x["raw_exact_json"] for x in subset)}
    (evidence / "summary.json").write_text(json.dumps(summary, indent=2))
    print("BENCHMARK_SUMMARY " + json.dumps(summary), flush=True)
    assert summary["foundry"]["passed"] == 4, "Customer Zero inventory gate failed"
    print("CUSTOMER_ZERO_REPO_PASS", flush=True)

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("phase", choices=["design", "run"])
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--target", type=Path)
    p.add_argument("--baseline", type=Path)
    p.add_argument("--snapshot", type=Path)
    p.add_argument("--evidence", type=Path)
    p.add_argument("--source-commit")
    args = p.parse_args()
    if args.phase == "design":
        create(args.out)
    else:
        if not all((args.target, args.baseline, args.snapshot, args.evidence, args.source_commit)):
            p.error("run requires target, baseline, snapshot, evidence and source-commit")
        evaluate(args)
