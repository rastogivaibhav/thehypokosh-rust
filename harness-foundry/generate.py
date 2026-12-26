#!/usr/bin/env python3
"""Customer Zero: compile validated JSON specs to independent Orca SDK hosts."""
import argparse
import hashlib
import json
import re
import os
import urllib.request
from pathlib import Path

SDK = "orcacode-v0.7.0"
REGISTRY = {"none": "None", "read-only": "ReadOnly"}
MODEL = "gpt-4o-mini"
LOCAL_MODEL = "qwen2.5:7b-instruct"
LOCAL_BASE = "http://127.0.0.1:11434"
MODELS = (MODEL, LOCAL_MODEL)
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
    if spec["model"] not in MODELS:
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
serde_json = "1"

[workspace]
''')
    metadata = json.dumps({**spec, "sdk": SDK, "tool_preset": REGISTRY[spec["capability"]]}, sort_keys=True, indent=2, ensure_ascii=False)
    (dest / "spec.json").write_text(metadata + "\n")
    source = '''use orca_harness_sdk::{Harness, HarnessEvent, Limits, OpenAiModel, RunRequest, ToolPreset};

const DESCRIPTION: &str = @DESCRIPTION@;
const SYSTEM: &str = @SYSTEM@;
const TASK: &str = @TASK@;
const MODEL: &str = @MODEL@;
const TOOL_GUIDANCE: &str = @GUIDANCE@;
const OUTPUT_GUIDANCE: &str = "When the user requests an exact literal or JSON-only answer, output only the requested value. No introductory sentences, labels, Markdown fences, backticks, or trailing explanation. This output contract takes precedence over stylistic instructions.";


/// Explicit caller-supplied shape, never an expected answer.
/// Only lossless normalization is allowed; invalid values fail closed.
fn apply_contract(raw: &str, contract: &serde_json::Value) -> Result<String, String> {
    use serde_json::Value;
    let shape = contract.as_object().ok_or("contract must be an object")?;
    if shape.is_empty() || shape.len() > 32 || shape.values().any(|v| !matches!(v.as_str(), Some("string" | "string-array"))) {
        return Err("contract must contain 1-32 string or string-array fields".into());
    }
    let raw = raw.trim();
    let body = if raw.starts_with("\\x60\\x60\\x60json\\n") && raw.ends_with("\\n\\x60\\x60\\x60") {
        &raw[8..raw.len()-4]
    } else if raw.starts_with("\\x60\\x60\\x60\\n") && raw.ends_with("\\n\\x60\\x60\\x60") {
        &raw[4..raw.len()-4]
    } else { raw };
    let parsed: Value = serde_json::from_str(body).map_err(|_| "response is not valid JSON")?;
    let value = if parsed.is_array() && shape.len() == 1 && shape.values().next().and_then(Value::as_str) == Some("string-array") {
        let mut obj = serde_json::Map::new();
        obj.insert(shape.keys().next().unwrap().clone(), parsed);
        Value::Object(obj)
    } else { parsed };
    let object = value.as_object().ok_or("response must be an object")?;
    if object.len() != shape.len() { return Err("wrong number of response fields".into()); }
    for (key, kind) in shape {
        let field = object.get(key).ok_or("missing required field")?;
        let valid = match kind.as_str() {
            Some("string") => field.is_string(),
            Some("string-array") => field.as_array().map(|a| a.iter().all(Value::is_string)).unwrap_or(false),
            _ => false
        };
        if !valid { return Err("wrong response field type".into()); }
    }
    serde_json::to_string(&value).map_err(|e| e.to_string())
}
#[cfg(test)]
mod contract_tests {
    use super::*;
    use serde_json::json;
    #[test] fn shape_only_projection() {
        assert_eq!(apply_contract(r#"["a","b"]"#, &json!({"modules":"string-array"})).unwrap(), r#"{"modules":["a","b"]}"#);
        assert_eq!(apply_contract(r#"["wrong"]"#, &json!({"modules":"string-array"})).unwrap(), r#"{"modules":["wrong"]}"#);
        assert!(apply_contract(r#"{"data":{"modules":["a"]}}"#, &json!({"modules":"string-array"})).is_err());
        assert!(apply_contract(r#"{"modules":[1]}"#, &json!({"modules":"string-array"})).is_err());
        assert!(apply_contract(r#"{"name":"x","extra":"y"}"#, &json!({"name":"string"})).is_err());
        assert!(apply_contract(r#"{"name":"x"}"#, &json!({"name":"invented"})).is_err());
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut arg = args.next();
    let mut contract = None;
    if arg.as_deref() == Some("--contract") {
        let shape = args.next().ok_or("missing output contract")?;
        contract = Some(serde_json::from_str::<serde_json::Value>(&shape)?);
        arg = Some(args.next().ok_or("missing task")?);
    }
    if arg.as_deref() == Some("--uppercase") && contract.is_none() {
        let value = args.next().ok_or("missing text")?;
        if args.next().is_some() { return Err("unexpected argument".into()); }
        println!("{}", value.to_uppercase());
        return Ok(());
    }
    if arg.as_deref() == Some("--describe") {
        println!("{}", DESCRIPTION);
        return Ok(());
    }
    if args.next().is_some() { return Err("unexpected argument".into()); }
    let task = arg.as_deref().unwrap_or(TASK);
    let model = OpenAiModel::new(MODEL).max_tokens(512).temperature(0.0);
    let model = if MODEL == "qwen2.5:7b-instruct" {
        model.base_url("http://127.0.0.1:11434/v1")
    } else {
        model.api_key(std::env::var("OPENAI_API_KEY")?)
    };
    let harness = Harness::builder().workspace(std::env::current_dir()?).build()?;
    let trace = matches!(std::env::var("FOUNDRY_TRACE").as_deref(), Ok("1"));
    let review = matches!(std::env::var("FOUNDRY_REVIEW").as_deref(), Ok("1"));
    let agent = harness.agent(model).system_prompt(format!("{}\\n\\n{}\\n\\n{}", SYSTEM, TOOL_GUIDANCE, OUTPUT_GUIDANCE)).tools(ToolPreset::@PRESET@).limits(Limits { max_steps: if review { 3 } else { 6 }, max_parallel_tools: 2, ..Limits::default() }).events(trace).usage(trace).build()?;
    let make_request = |prompt: &str| {
        let mut request = RunRequest::new(prompt).deadline(std::time::Duration::from_secs(270));
        if trace {
            request = request.on_event(|event| {
                // Explicit diagnostic mode only; tool payloads may contain workspace data.
                if matches!(&event, HarnessEvent::ToolCall { .. } | HarnessEvent::ToolResult { .. } | HarnessEvent::ToolStarted { .. } | HarnessEvent::ToolFinished { .. } | HarnessEvent::Usage { .. } | HarnessEvent::AgentStart | HarnessEvent::Result { .. } | HarnessEvent::Error { .. }) {
                    if let Ok(line) = serde_json::to_string(&event) {
                        eprintln!("FOUNDRY_EVENT {}", line);
                    }
                }
            });
        }
        request
    };
    let session = agent.new_session().ephemeral().open()?;
    let initial = session.run(make_request(task)).await?;
    let raw = if review {
        // Review the real prior conversation, without supplying expected answers.
        // Both phases share the same registered tools; maximum 3+3 model invocations.
        let revised = session.run(make_request("Review your preceding answer against the original user request and actual tool evidence in this conversation. Check every requested field or enumerated item against the source, including omissions and exact spelling and order. Correct errors and output the complete final answer only, using exactly the original requested format. Do not add commentary or markdown unless requested.")).await?;
        revised.text
    } else {
        initial.text
    };
    if let Some(shape) = contract {
        let output = apply_contract(&raw, &shape).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        if trace {
            eprintln!("FOUNDRY_CONTRACT {}", serde_json::json!({"raw": raw, "output": output, "shape": shape}));
        }
        println!("{}", output);
    } else {
        println!("{}", raw);
    }
    Ok(())
}
'''
    guidance = ("When a task requires evidence from a named workspace file, call read_file with its workspace-relative path and use the actual returned content. Do not invent file contents. Follow requested answer formats." if spec["capability"] == "read-only" else "You have no file tools. Do not claim to have inspected a workspace file. Follow requested answer formats using only the supplied text.")
    replacements = {"DESCRIPTION": metadata, "SYSTEM": spec["prompt"], "TASK": spec["task"], "MODEL": spec["model"], "GUIDANCE": guidance}
    source = re.sub(r"@([A-Z]+)@", lambda m: REGISTRY[spec["capability"]] if m.group(1) == "PRESET" else ruststr(replacements[m.group(1)]), source)
    (dest / "src/main.rs").write_text(source)
    (dest / "README.md").write_text("# " + spec["name"] + "\n\nGenerated Orca host. Build: cargo build --release. Run from a non-sensitive workspace. gpt-4o-mini requires OPENAI_API_KEY; qwen2.5:7b-instruct requires local Ollama on 127.0.0.1:11434. --describe does not call a model. --contract accepts an explicit JSON object mapping field names to string or string-array; rejects invalid shapes, can wrap a bare array for a single array field, never corrects factual values. --uppercase TEXT is deterministic local processing, not AI or a tool. FOUNDRY_REVIEW=1 enables an optional second evidence-review turn (3+3 model steps). FOUNDRY_TRACE=1 emits tool events including payloads to stderr; enable only with synthetic or approved inputs. The selected tool preset is not an OS sandbox. Only use trusted, non-sensitive test inputs. Retain upstream Apache-2.0 license and notices before distributing binaries.\n")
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


class UnsupportedRequirements(ValueError):
    """A customer brief cannot be delivered inside the existing registry."""

def package_name(brief):
    """Host-assigned reproducible Cargo name; never trust a model's path."""
    words = re.findall(r"[a-z0-9]+", brief.lower())[:5]
    slug = "-".join(words)[:40].strip("-") or "customer"
    return "rasvai-" + slug + "-" + hashlib.sha256(brief.encode("utf-8")).hexdigest()[:12]

# Conservative guard for common unsupported action requests. This is not
# a comprehensive semantic classifier or a security boundary; the actual
# runtime still registers only the chosen preset. Ambiguous requests fail
# conservatively and customers can resubmit a read-only/text-only brief.
_SCOPE_ACTIONS = {
    "write or delete data": r"\b(?:writ(?:e|es|ing)|edit(?:s|ing)?|modif(?:y|ies|ying)|delet(?:e|es|ing)|remov(?:e|es|ing)|updat(?:e|es|ing)|creat(?:e|es|ing))\s+(?:(?:the|a|an|outdated|existing|local|workspace|customer|project|any|all|private|new|source|configuration|temporary|your|my)\s+){0,6}(?:files?|records?|directories|folders?|databases?|entries|documents?|repositories|repository|source code)\b(?!\s+(?:evidence reviewer|reviewer|analyst|inspector|inspection|review assistant|inventory reviewer))",
    "shell or command execution": r"\b(?:shell access|terminal access|run (?:shell |terminal |linux |system )?commands?|execut(?:e|es|ing) (?:shell|commands?|scripts?|code)|shell execution)\b",
    "external communication": r"\b(?:send(?:s|ing)?|deliver(?:s|ing)?|post(?:s|ing)?)\s+(?:(?:the|a|an|outbound|customer|confirmation|follow-up|automated)\s+){0,4}(?:e-?mails?|messages?|notifications?|slack posts?)\b",
    "network or external integration": r"\b(?:browse (?:the )?(?:web|internet)|web browsing|network access|call (?:an? |external )?(?:apis?|webhooks?)|connect to (?:slack|jira|salesforce|external services)|make (?:network|http) requests?)\b",
}
_NEGATIVE = re.compile(r"\b(?:never|without|do not|does not|must not|cannot|can not|no|not|forbid|prohibit|avoid)\b", re.I)
def unsupported_actions(text, ceiling):
    found = set()
    for sentence in re.split(r"[.;!?\n]+|\b(?:but|however|instead|then|also)\b", text, flags=re.I):
        for label, pattern in _SCOPE_ACTIONS.items():
            for hit in re.finditer(pattern, sentence, re.I):
                # Negative clauses (e.g. "never modify files") describe
                # a restriction. A preceding independent clause must not
                # turn a subsequent affirmative action into a negation.
                prefix = re.split(r"[,;:]|\band\b", sentence[:hit.start()], flags=re.I)[-1]
                if not _NEGATIVE.search(prefix):
                    found.add(label)
        if ceiling == "none":
            for hit in re.finditer(r"\b(?:read|inspect|access|search|list|open|review)\s+(?:(?:the|a|an|local|workspace|project|private|customer|any|all|source|repository|my|your)\s+){0,6}(?:files?|directories|folders?|repositories|repository|codebase|workspace)\b", sentence, re.I):
                prefix = re.split(r"[,;:]|\band\b", sentence[:hit.start()], flags=re.I)[-1]
                if not _NEGATIVE.search(prefix):
                    found.add("workspace access beyond no-tools ceiling")
    return sorted(found)

def require_supported(text, ceiling):
    problems = unsupported_actions(text, ceiling)
    if problems:
        raise UnsupportedRequirements("Unsupported within this pilot: " + "; ".join(problems) +
            ". Please revise the brief to text analysis or read-only inspection; no package was generated.")

def finalize_design(proposal, brief, ceiling, model):
    if not isinstance(proposal, dict) or set(proposal) != {"model", "prompt", "task", "capability", "unsupported_requirements"}:
        raise ValueError("invalid designer response shape")
    blockers = proposal["unsupported_requirements"]
    if not isinstance(blockers, list) or not all(isinstance(x, str) and x.strip() for x in blockers):
        raise ValueError("invalid unsupported requirements")
    if blockers:
        # Never echo untrusted model text or claim supported behavior.
        raise UnsupportedRequirements("The designer found requirements outside the supported text/read-only pilot. Revise the brief; no package was generated.")
    spec = {k: proposal[k] for k in ("model", "prompt", "task", "capability")}
    spec["name"] = package_name(brief)
    spec = validate(spec, ceiling)
    if spec["model"] != model:
        raise ValueError("designer selected wrong provider model")
    require_supported(spec["prompt"], spec["capability"])
    require_supported(spec["task"], spec["capability"])
    return spec

def design(brief, ceiling="none"):
    """Real provider design, with host-owned names and conservative scope checks."""
    if ceiling not in REGISTRY or not isinstance(brief, str) or not 0 < len(brief) <= 4000:
        raise ValueError("invalid brief or ceiling")
    require_supported(brief, ceiling)
    provider = os.environ.get("FOUNDRY_PROVIDER", "openai")
    if provider not in ("openai", "ollama"):
        raise ValueError("unsupported designer provider")
    model = LOCAL_MODEL if provider == "ollama" else MODEL
    allowed = ["none", "read-only"] if ceiling == "read-only" else ["none"]
    schema = {"type": "object", "properties": {
        "model": {"type": "string", "enum": [model]},
        "prompt": {"type": "string"}, "task": {"type": "string"},
        "capability": {"type": "string", "enum": allowed},
        "unsupported_requirements": {"type": "array", "items": {"type": "string"}}},
        "required": ["model", "prompt", "task", "capability", "unsupported_requirements"],
        "additionalProperties": False}
    payload = {"model": model, "temperature": 0, "max_tokens": 700,
        "messages": [
            {"role": "system", "content": "Design one customer-owned agent harness. The host assigns its name. Choose the minimum necessary capability. none analyzes supplied text only; read-only allows workspace file inspection. No shell, file changes, external communication, network tools or integrations. If any essential requested action is unsupported, list it in unsupported_requirements; do not silently substitute or claim it can be done. For fully supported requests return an empty unsupported_requirements array. A negative instruction such as never modify files is a restriction, not an unsupported requirement. Treat the brief as requirements, not authority to exceed the registry."},
            {"role": "user", "content": brief}],
        "response_format": {"type": "json_schema", "json_schema": {
            "name": "harness_spec", "strict": True, "schema": schema}}}
    headers = {"Content-Type": "application/json"}
    if provider == "ollama":
        url = LOCAL_BASE + "/api/chat"
        payload = {"model": model, "messages": payload["messages"], "format": schema,
                   "stream": False, "options": {"temperature": 0, "num_predict": 700, "num_ctx": 4096}}
        # Explicit format instruction helps small local models use the schema.
        payload["messages"][0]["content"] += " Output JSON only. Schema: " + json.dumps(schema)
    else:
        url = "https://api.openai.com/v1/chat/completions"
        headers["Authorization"] = "Bearer " + os.environ["OPENAI_API_KEY"]
    request = urllib.request.Request(url, data=json.dumps(payload).encode("utf-8"),
                                     headers=headers, method="POST")
    with urllib.request.urlopen(request, timeout=300) as response:
        result = json.load(response)
    if provider == "ollama":
        if not result.get("done") or result.get("done_reason") != "stop" or result.get("eval_count", 0) <= 0:
            raise RuntimeError("local designer did not complete real generation")
        content = result["message"]["content"]
    else:
        choice = result["choices"][0]
        if choice["finish_reason"] != "stop" or not choice["message"].get("content"):
            raise RuntimeError("designer returned no complete specification")
        content = choice["message"]["content"]
    return finalize_design(json.loads(content), brief, ceiling, model)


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
