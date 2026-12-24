#!/usr/bin/env python3
"""Customer Zero: compile validated JSON specs to independent Orca SDK hosts."""
import argparse
import json
import re
from pathlib import Path

SDK = "orcacode-v0.7.0"
PROFILES = [
    {"name": "rasvai-repo-review", "model": "gpt-4o-mini",
     "prompt": "You are RASVAI's read-only Rust repository reviewer. Inspect repository files and report risks and evidence. Never modify files.",
     "task": "Review README.md and Cargo.toml. Identify three actionable engineering risks with file references."},
    {"name": "rasvai-memory-review", "model": "gpt-4o-mini",
     "prompt": "You are RASVAI's read-only causal memory architecture analyst. Inspect the repository and explain temporal memory invariants. Distinguish evidence from inference. Never modify files.",
     "task": "Inspect README.md and src/lib.rs. Summarize the memory architecture and identify missing invariant tests."},
]
def validate(spec):
    if not isinstance(spec, dict) or set(spec) != {"name", "model", "prompt", "task"}:
        raise ValueError("expected exactly name, model, prompt, task")
    if not all(isinstance(v, str) and 0 < len(v) <= 8000 for v in spec.values()):
        raise ValueError("invalid string")
    if not re.fullmatch(r"[a-z][a-z0-9-]{1,60}", spec["name"]):
        raise ValueError("invalid package name")
    if spec["model"] != "gpt-4o-mini":
        raise ValueError("model not in MVP registry")
    return spec

def ruststr(value):
    # Rust raw strings avoid escaping arbitrary valid prompt text as source.
    for n in range(1, 256):
        hashes = "#" * n
        if '"' + hashes not in value:
            return 'r' + hashes + '"' + value + '"' + hashes
    raise ValueError("cannot encode Rust string")

def generate(spec, out):
    spec = validate(spec)
    dest = out / spec["name"]
    dest.mkdir(parents=True, exist_ok=False)
    (dest / "src").mkdir()
    (dest / "Cargo.toml").write_text(f'''[package]
name = "{spec["name"]}"
version = "0.1.0"
edition = "2021"

[dependencies]
orca-harness-sdk = {{ git = "https://github.com/okikorg/orca-harness", tag = "{SDK}" }}
tokio = {{ version = "1", features = ["macros", "rt-multi-thread"] }}

[workspace]
''')
    metadata = json.dumps({**spec, "sdk": SDK, "tool_preset": "ReadOnly"}, sort_keys=True, indent=2, ensure_ascii=False)
    (dest / "spec.json").write_text(metadata + "\n")
    source = '''use orca_harness_sdk::{Harness, OpenAiModel, ToolPreset};

const DESCRIPTION: &str = @DESCRIPTION@;
const SYSTEM: &str = @SYSTEM@;
const TASK: &str = @TASK@;
const MODEL: &str = @MODEL@;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let arg = args.next();
    if arg.as_deref() == Some("--describe") {
        println!("{}", DESCRIPTION);
        return Ok(());
    }
    let task = arg.as_deref().unwrap_or(TASK);
    let model = OpenAiModel::new(MODEL).api_key(std::env::var("OPENAI_API_KEY")?);
    let harness = Harness::builder().workspace(std::env::current_dir()?).build()?;
    let agent = harness.agent(model).system_prompt(SYSTEM).tools(ToolPreset::ReadOnly).build()?;
    let session = agent.new_session().ephemeral().open()?;
    let result = session.run(task).await?;
    println!("{}", result.text);
    Ok(())
}
'''
    replacements = {"DESCRIPTION": metadata, "SYSTEM": spec["prompt"], "TASK": spec["task"], "MODEL": spec["model"]}
    source = re.sub(r"@([A-Z]+)@", lambda m: ruststr(replacements[m.group(1)]), source)
    (dest / "src/main.rs").write_text(source)
    (dest / "README.md").write_text("# " + spec["name"] + "\n\nGenerated Orca host. Build: cargo build --release. Run the binary from a non-sensitive test workspace with OPENAI_API_KEY set. --describe does not call a model. The ReadOnly preset is not an OS sandbox. Retain upstream Apache-2.0 license and notices before distributing binaries.\n")
    return dest

def selftest():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        a = generate(PROFILES[0], root)
        b = generate(PROFILES[1], root)
        assert a != b
        assert (a / "src/main.rs").read_text() != (b / "src/main.rs").read_text()
        assert 'ToolPreset::ReadOnly' in (a / "src/main.rs").read_text()
        for bad in [{"name": "../escape"}, {**PROFILES[0], "tools": "shell"}, {**PROFILES[0], "model": "unknown"}]:
            try:
                validate(bad)
            except ValueError:
                continue
            raise AssertionError("invalid spec accepted")
        print("Generator acceptance tests passed")

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, default=Path("generated"))
    parser.add_argument("--spec", type=Path)
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args()
    if args.selftest:
        selftest()
    else:
        for spec in ([json.loads(args.spec.read_text())] if args.spec else PROFILES):
            print(generate(spec, args.out))
