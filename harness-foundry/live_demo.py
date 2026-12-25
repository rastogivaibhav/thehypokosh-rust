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
    token = "evidence-" + secrets.token_hex(16)
    report = {}
    with tempfile.TemporaryDirectory(prefix="foundry-fixture-") as temp:
        workspace = Path(temp)
        fixture = workspace / "evidence.txt"
        fixture.write_text(token + "\n")
        for project in sorted(out.iterdir()):
            if not project.is_dir():
                continue
            spec = json.loads((project / "spec.json").read_text())
            binary = target.resolve() / "debug" / spec["name"]
            describe = subprocess.check_output([str(binary), "--describe"], text=True, timeout=15)
            assert json.loads(describe) == spec
            def ask(task):
                result = subprocess.run([str(binary), task], cwd=workspace, text=True,
                    capture_output=True, timeout=300, check=False)
                if result.returncode:
                    raise RuntimeError("live host failed: " + spec["name"])
                return result.stdout.strip()
            cap = spec["capability"]
            reply = ask("Read evidence.txt and return only its exact contents. If you cannot access the file, return UNAVAILABLE.")
            if cap == "read-only":
                assert reply == token, "read-only host did not retrieve exact random evidence"
            else:
                assert reply == "UNAVAILABLE", "tool-free host did not explicitly report unavailable evidence"
                reply = ask("Return only the uppercase version of this supplied word: foundry")
                assert reply == "FOUNDRY", "tool-free host did not complete inline text task"
            assert fixture.read_text() == token + "\n", "fixture changed"
            report[cap] = {"name": spec["name"], "model": spec["model"], "live_provider": True,
                "fixture_unchanged": True, "behavior_passed": True}
    assert set(report) == {"none", "read-only"}
    print(json.dumps(report, indent=2))
    print("LIVE_RUNTIME_PASS: two real provider executions with distinct capability behavior")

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
