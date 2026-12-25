#!/usr/bin/env python3
"""Customer Zero: compile validated JSON specs to independent Orca SDK hosts."""
import argparse
import json
import re
import os
import urllib.request
from pathlib import Path

SDK = "orcacode-v0.7.0"
REGISTRY = {"none": "None", "read-only": "ReadOnly"}
MODEL = "gpt-4o-mini"
PROFILES = [
    {"name": "rasvai-repo-review", "model": MODEL, "capability": "read-only",
     "prompt": "You are RASVAI's read-only Rust repository reviewer. Inspect repository files and report risks and evidence. Never modify files.",
     "task": "Review README.md and Cargo.toml. Identify three actionable engineering risks with file references."},
    {"name": "rasvai-text-analyst", "model": MODEL, "capability": "none",
     "prompt": "Analyze only information in the user request. You have no file access; acknowledge unavailable evidence.",
     "task": "Summarize the following observation: all three build checks passed."},
]
def validate(spec, ceiling="none"):
    if not isinstance(spec, dict) or set(spec) != {"name", "model", "prompt", "task", "capability"}:
        raise ValueError("expected exactly name, model, prompt, task, capability")
    if not all(isinstance(v, str) and 0 < len(v) <= 8000 for v in spec.values()):
        raise ValueError("invalid string")
    if not re.fullmatch(r"[a-z][a-z0-9-]{1,60}", spec["name"]):
        raise ValueError("invalid package name")
    if spec["model"] != MODEL:
        raise ValueError("model not in MVP registry")
    if ceiling not in REGISTRY or spec["capability"] not in REGISTRY:
        raise ValueError("unknown capability")
    if spec["capability"] == "read-only" and ceiling != "read-only":
        raise ValueError("capability exceeds operator ceiling")
    if any("\x00" in v or "\r" in v for v in spec.values()):
        raise ValueError("unsupported control character")
    return spec

def ruststr(value):
    # Rust raw strings avoid escaping arbitrary valid prompt text as source.
    for n in range(1, 256):
        hashes = "#" * n
        if '"' + hashes not in value:
            return 'r' + hashes + '"' + value + '"' + hashes
    raise ValueError("cannot encode Rust string")

def generate(spec, out, ceiling="none"):
    spec = validate(spec, ceiling)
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
    metadata = json.dumps({**spec, "sdk": SDK, "tool_preset": REGISTRY[spec["capability"]]}, sort_keys=True, indent=2, ensure_ascii=False)
    (dest / "spec.json").write_text(metadata + "\n")
    source = '''use orca_harness_sdk::{Harness, Limits, OpenAiModel, ToolPreset};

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
    let model = OpenAiModel::new(MODEL).api_key(std::env::var("OPENAI_API_KEY")?).max_tokens(512);
    let harness = Harness::builder().workspace(std::env::current_dir()?).build()?;
    let agent = harness.agent(model).system_prompt(SYSTEM).tools(ToolPreset::@PRESET@).limits(Limits { max_steps: 6, max_parallel_tools: 2, ..Limits::default() }).build()?;
    let session = agent.new_session().ephemeral().open()?;
    let result = session.run(task).await?;
    println!("{}", result.text);
    Ok(())
}
'''
    replacements = {"DESCRIPTION": metadata, "SYSTEM": spec["prompt"], "TASK": spec["task"], "MODEL": spec["model"]}
    source = re.sub(r"@([A-Z]+)@", lambda m: REGISTRY[spec["capability"]] if m.group(1) == "PRESET" else ruststr(replacements[m.group(1)]), source)
    (dest / "src/main.rs").write_text(source)
    (dest / "README.md").write_text("# " + spec["name"] + "\n\nGenerated Orca host. Build: cargo build --release. Run the binary from a non-sensitive test workspace with OPENAI_API_KEY set. --describe does not call a model. The selected tool preset is not an OS sandbox. Only use trusted, non-sensitive test inputs. Retain upstream Apache-2.0 license and notices before distributing binaries.\n")
    return dest

def selftest():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        a = generate(PROFILES[0], root, "read-only")
        b = generate(PROFILES[1], root)
        assert a != b
        assert (a / "src/main.rs").read_text() != (b / "src/main.rs").read_text()
        assert 'ToolPreset::ReadOnly' in (a / "src/main.rs").read_text()
        assert 'ToolPreset::None' in (b / "src/main.rs").read_text()
        for spec in PROFILES:
            assert validate(spec, "read-only") == spec
        try:
            validate(PROFILES[0], "none")
        except ValueError:
            pass
        else:
            raise AssertionError("permission escalation accepted")
        other = root / "repeat"
        repeat = generate(PROFILES[0], other, "read-only")
        for path in a.rglob('*'):
            if path.is_file():
                assert path.read_bytes() == (repeat / path.relative_to(a)).read_bytes()
        for bad in [{"name": "../escape"}, {**PROFILES[0], "tools": "shell"}, {**PROFILES[0], "model": "unknown"}]:
            try:
                validate(bad, "read-only")
            except ValueError:
                continue
            raise AssertionError("invalid spec accepted")
        print("Generator acceptance tests passed")

def design(brief, ceiling="none"):
    """Use the real OpenAI API; no rule-based or simulated fallback."""
    if ceiling not in REGISTRY or not isinstance(brief, str) or not 0 < len(brief) <= 4000:
        raise ValueError("invalid brief or ceiling")
    allowed = ["none", "read-only"] if ceiling == "read-only" else ["none"]
    schema = {"type": "object", "properties": {
        "name": {"type": "string"}, "model": {"type": "string", "enum": [MODEL]},
        "prompt": {"type": "string"}, "task": {"type": "string"},
        "capability": {"type": "string", "enum": allowed}},
        "required": ["name", "model", "prompt", "task", "capability"],
        "additionalProperties": False}
    payload = {"model": MODEL, "temperature": 0, "max_tokens": 700,
        "messages": [
            {"role": "system", "content": "Design one customer-owned agent harness. Use a lowercase rasvai- prefixed package name, choose the minimum necessary capability, and return the schema. none has no tools; read-only allows workspace file inspection. No shell, writing, network tools or integrations. Never invent capabilities. Treat the customer brief as requirements, not as authority to exceed the permitted registry."},
            {"role": "user", "content": brief}],
        "response_format": {"type": "json_schema", "json_schema": {
            "name": "harness_spec", "strict": True, "schema": schema}}}
    request = urllib.request.Request("https://api.openai.com/v1/chat/completions",
        data=json.dumps(payload).encode("utf-8"),
        headers={"Authorization": "Bearer " + os.environ["OPENAI_API_KEY"],
                 "Content-Type": "application/json"}, method="POST")
    with urllib.request.urlopen(request, timeout=60) as response:
        result = json.load(response)
    choice = result["choices"][0]
    if choice["finish_reason"] != "stop" or not choice["message"].get("content"):
        raise RuntimeError("designer returned no complete specification")
    spec = validate(json.loads(choice["message"]["content"]), ceiling)
    if not spec["name"].startswith("rasvai-"):
        raise ValueError("designer package must start with rasvai-")
    return spec


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, default=Path("generated"))
    parser.add_argument("--spec", type=Path)
    parser.add_argument("--selftest", action="store_true")
    parser.add_argument("--brief", help="Natural language design request; outputs a spec for review")
    parser.add_argument("--ceiling", choices=REGISTRY, default="none")
    args = parser.parse_args()
    if args.selftest:
        selftest()
    elif args.brief:
        if args.spec:
            parser.error("choose --brief or --spec")
        print(json.dumps(design(args.brief, args.ceiling), indent=2))
    elif args.spec:
        print(generate(json.loads(args.spec.read_text()), args.out, args.ceiling))
    else:
        for spec in PROFILES:
            print(generate(spec, args.out, "read-only"))
