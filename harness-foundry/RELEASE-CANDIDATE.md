# Harness Foundry v0.1 — release candidate qualification

**Status: feature-frozen candidate, not a qualified release.** Do not merge, tag, publish, expand the component registry, or claim production readiness until the release gates below pass and the owner reviews the evidence.

## Scope

Two existing capability profiles only: no tools and read-only workspace tools. The underlying Orca version and supported model choices are unchanged. No shell, write, network, memory or additional integrations are introduced. Read-only tools are not an operating-system sandbox.

## Closed experiments

- Run [#12](https://github.com/rastogivaibhav/thehypokosh-rust/actions/runs/51933349126): real local LLM architecture, two compiled applications and all three synthetic runtime tasks passed once.
- Run [#16](https://github.com/rastogivaibhav/thehypokosh-rust/actions/runs/51944197077): original Foundry 2/4, stock Orca 3/4. Both read the requested files on all four tasks. Foundry 891.245 s, stock 843.641 s.
- Run [#21](https://github.com/rastogivaibhav/thehypokosh-rust/actions/runs/51949612706): reviewed Foundry 2/4, stock 1/4. Foundry 398.556 s, stock 417.226 s. The API answer had the correct ordered module values but wrong JSON shape; the model-only uppercase test also failed. The review stage did not increase Foundry's observed pass count. Do not infer general superiority or compare absolute timing between the different warm/cold configurations.

## Reliability strategy

The caller supplies a typed output shape (field names and string/string-array types, not expected answers). Generated hosts validate JSON and can losslessly wrap a bare array in the sole explicitly named array field or strip an enclosing JSON code fence. Incorrect values, missing fields, extra fields and invalid types remain errors or fail independent factual scoring. Raw model output and delivered results are scored separately. This is a product-level contract benchmark, not a raw model-quality comparison. The optional second review turn is retained but is off by default and is not the benchmark variant.

Deterministic uppercase is an explicit native operation, never a hidden substitution for an AI response. The original model-only uppercase result is retained as an observation, not a release gate for the new native operation. Real model file refusal and read-only retrieval remain gates. This changes the product acceptance contract transparently; it does not retroactively turn previous failures into successes.

## Customer experience (local pilot)

1. Install Rust and Python 3.11+; start local Ollama with qwen2.5:7b-instruct available.
2. From the branch root: `python3 harness-foundry/designer.py`
3. Open http://127.0.0.1:8765. Supply a non-sensitive brief and maximum permission. Review the proposed spec and explicitly approve.
4. Download source ZIP, or select local compile/smoke-test for an OS-specific debug executable and lockfile. Build requires dependency network access and sufficient disk space.
5. Independently qualify the customer's actual tasks before operational use.

The interface binds to loopback, not the public internet. Hosted-provider use is opt-in through FOUNDRY_PROVIDER and approved credentials. Source-only downloads are explicitly marked uncompiled. Local builds are explicitly marked as smoke-tested, not customer-runtime-qualified.

## Release gates

- Generator deterministic acceptance and permission ceiling tests.
- Generated Rust contract unit tests and compile/manifest tests.
- Real local model selects distinct capability profiles; file retrieval and exact answer, no-tool refusal, native text operation, file integrity.
- Real repository inventory benchmark: four Foundry delivered results pass, raw model outcomes and stock outcomes separately disclosed. Comparison uses the same model, bounded step/token limits, and source snapshots. A small benchmark is not general efficacy proof.
- Real browser HTTP flow: local-model design, CSRF/origin rejection, explicit approval, compile/contract tests/manifest verification, one-time artifact export.
- Repeatability: independently rerun final candidate; preserve all failures and results. No claims of repeatable reliability from a single green run.
- Distribution: review dependency redistribution notices and license obligations, and test on the intended customer OS before public binary release.

No registry expansion until qualified demonstration and credible paying-customer interest. Start with a paid design-and-delivery pilot, not a hosted multi-tenant service.
