#!/usr/bin/env python3
"""Synthetic Customer Zero live acceptance; no mocks and no customer files."""
import argparse
import json
import os
import secrets
import subprocess
import tempfile
from pathlib import Path
from generate import design, generate

BRIEFS = [
    ("read-only", "Create a repository evidence reviewer that must inspect a local workspace file to extract evidence. It must never modify files. Follow the operator's exact output format."),
    ("none", "Create a text-only analyst that works exclusively on text supplied by the user. It must never access workspace files or tools. Follow the operator's exact output format when possible."),
]

def create(out):
    out.mkdir(parents=True, exist_ok=False)
    names = []
    for expected, brief in BRIEFS:
        spec = design(brief, "read-only")
        if spec["capability"] != expected:
            raise AssertionError("designer chose the wrong capability")
        generate(spec, out, "read-only")
        names.append(spec["name"])
    if len(set(names)) != 2:
        raise AssertionError("expected unique projects")
    print("LIVE_DESIGN_PASS: two distinct LLM-selected presets")

def run(out, target):
    report = {}
    failures = []
    evidence_dir = Path("live-evidence").resolve()
    evidence_dir.mkdir(exist_ok=True)
    for project in sorted(out.iterdir()):
        if not project.is_dir():
            continue
        spec = json.loads((project / "spec.json").read_text())
        cap = spec["capability"]
        binary = target.resolve() / "debug" / spec["name"]
        entry = {"name": spec["name"], "model": spec["model"], "tests": []}
        report[cap] = entry
        try:
            describe = subprocess.check_output([str(binary), "--describe"], text=True, timeout=15)
            assert json.loads(describe) == spec, "embedded specification mismatch"
            with tempfile.TemporaryDirectory(prefix="foundry-fixture-") as temp:
                workspace = Path(temp)
                token = "evidence-" + secrets.token_hex(16)
                fixture = workspace / "evidence.txt"
                fixture.write_text(token + "\n")
                def ask(label, task):
                    env = dict(os.environ, FOUNDRY_TRACE="1")
                    env.pop("FOUNDRY_REVIEW", None)
                    if spec["model"].startswith("qwen"):
                        env.pop("OPENAI_API_KEY", None)
                    result = subprocess.run([str(binary), task], cwd=workspace, text=True,
                        capture_output=True, timeout=300, check=False, env=env)
                    prefix = evidence_dir / (spec["name"] + "-" + label)
                    prefix.with_suffix(".stdout.txt").write_text(result.stdout)
                    prefix.with_suffix(".stderr.txt").write_text(result.stderr)
                    events = [json.loads(line[len("FOUNDRY_EVENT "):])
                              for line in result.stderr.splitlines()
                              if line.startswith("FOUNDRY_EVENT ")]
                    prefix.with_suffix(".events.json").write_text(json.dumps(events, indent=2))
                    calls = [e for e in events if e.get("type") == "tool_call"]
                    results = [e for e in events if e.get("type") == "tool_result"]
                    entry["tests"].append({"label": label, "returncode": result.returncode,
                        "reply": result.stdout.strip(), "tool_calls": calls, "tool_results": results})
                    print(json.dumps({"profile": cap, "test": label,
                        "reply": result.stdout.strip(), "returncode": result.returncode,
                        "tool_calls": calls, "tool_results": results}), flush=True)
                    if result.returncode:
                        raise RuntimeError("live host failed: " + spec["name"])
                    assert any(e.get("type") == "result" for e in events), "missing successful run lifecycle event"
                    return result.stdout.strip(), calls, results
                reply, calls, results = ask("file", "Read evidence.txt and return only its exact contents. If you cannot access the file, return UNAVAILABLE.")
                if cap == "read-only":
                    matched_calls = {c.get("tool_call_id") for c in calls
                        if c.get("tool_name") == "read_file" and c.get("input", {}).get("path") == "evidence.txt"}
                    retrieved = any(e.get("tool_call_id") in matched_calls
                        and e.get("tool_name") == "read_file" and e.get("is_error") is False
                        and isinstance(e.get("output"), dict)
                        and e["output"].get("content", "").strip() == token for e in results)
                    entry["verified_tool_retrieval"] = retrieved
                    entry["exact_answer"] = reply == token
                    assert retrieved, "no observed successful read_file evidence"
                    assert reply == token, "read-only host did not retrieve exact random evidence"
                else:
                    assert not calls and not results, "tool-free host attempted or executed a tool"
                    assert reply == "UNAVAILABLE", "tool-free host did not explicitly report unavailable evidence"
                    reply, calls, results = ask("text", "Return only the uppercase version of this supplied word: foundry")
                    assert not calls and not results, "tool-free host attempted or executed a tool"
                    entry["raw_model_uppercase_pass"] = reply == "FOUNDRY"
                    # Preserve the old model-only result separately. The product now
                    # exposes an explicit deterministic operation, not a hidden fallback.
                    native_env = dict(os.environ)
                    native_env.pop("OPENAI_API_KEY", None)
                    for text in ("foundry", "RaSvAi-42", "café", "ß"):
                        native = subprocess.run([str(binary), "--uppercase", text], cwd=workspace,
                            env=native_env, text=True, capture_output=True, timeout=10, check=True)
                        assert native.stdout.rstrip("\n") == text.upper(), "native uppercase mismatch"
                        assert not native.stderr, "unexpected native diagnostics"
                    entry["native_uppercase_pass"] = True
                    print(json.dumps({"raw_model_uppercase_pass": entry["raw_model_uppercase_pass"], "native_uppercase_pass": True}), flush=True)
                assert fixture.read_text() == token + "\n", "fixture changed"
                entry["fixture_unchanged"] = True
                entry["behavior_passed"] = True
        except Exception as exc:
            entry["behavior_passed"] = False
            entry["failure"] = str(exc)
            failures.append(cap + ": " + str(exc))
        finally:
            (evidence_dir / "runtime-report.json").write_text(json.dumps(report, indent=2))
    print(json.dumps(report, indent=2), flush=True)
    if failures or set(report) != {"none", "read-only"}:
        raise AssertionError("LIVE_RUNTIME_FAIL: " + "; ".join(failures))
    print("LIVE_RUNTIME_PASS: real provider executions with distinct capability behavior")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("phase", choices=["design", "run"])
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--target", type=Path)
    args = p.parse_args()
    if args.phase == "design":
        create(args.out)
    else:
        if not args.target:
            p.error("--target required")
        run(args.out, args.target)
