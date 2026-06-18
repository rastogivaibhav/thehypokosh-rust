# Security Policy

## Supported Versions

The current supported line is the latest release branch.

## Reporting a Vulnerability

Please report vulnerabilities privately to the repository owner before opening a
public issue. Include:

- affected version or commit
- reproduction steps
- expected impact
- suggested mitigation, if known

## Dependency Review

Release candidates must pass:

- `cargo audit`
- `cargo deny check`

If either tool is unavailable locally, the CI workflow remains the authority for
the release decision.

## Security Posture

TheHypoKosh Core is a local Rust library. It does not currently expose network
listeners, authentication handlers, or remote execution surfaces. The primary
security concerns are therefore:

- dependency vulnerabilities
- corrupted or unverifiable release artifacts
- persistence format compatibility and data integrity
- accidental promotion of inferred or hypothetical reasoning paths as observed
  evidence
