# Distribution Guide

This repository is a library crate, so the primary release artifact is a
verifiable source bundle plus a packaged zip archive.

## What the release bundle contains

- `Cargo.toml`
- `Cargo.lock`
- `README.md`
- `LICENSE`
- `Dockerfile`
- `docker-compose.yml`
- `data/`
- `benchmarks/`
- `src/`
- `examples/`
- `tests/`
- `docs/`
- top-level project notes and roadmap documents
- `package-manifest.json`
- `checksums.sha256`

## Packaging workflow

1. Run the test suite.
2. Build the release bundle with `scripts/package-release.ps1`.
3. Inspect `package-manifest.json` and `checksums.sha256`.
4. Distribute the generated zip from `dist/artifacts/`.

For promoted releases, sign the artifact:

```powershell
scripts/package-release.ps1 -Sign -GpgKeyId <key-id>
```

## Checksum Scope

`checksums.sha256` covers the release payload files inside the staged bundle.
It intentionally excludes `package-manifest.json` and `checksums.sha256` to
avoid self-referential hashes. The zip archive has a separate `.zip.sha256`
file in `dist/artifacts/`.

## Signatures

When `-Sign` is used, the packaging script emits detached ASCII-armored GPG
signatures for:

- `dist/artifacts/thehypokosh-core-<version>.zip`
- `dist/artifacts/thehypokosh-core-<version>.zip.sha256`
- `dist/artifacts/thehypokosh-core-<version>.zip.asc`
- `dist/artifacts/thehypokosh-core-<version>.zip.sha256.asc`

## Why this format

The crate is not a binary application yet, so the safest distribution target is
the audited source bundle that can be rebuilt and verified anywhere.

## Release checklist

- tests pass
- release bundle is generated from the current tree
- manifest and checksums are present
- archive checksum is present
- promoted releases include detached signatures
- archive opens successfully
- the bundle contains no benchmark-specific scratch artifacts
