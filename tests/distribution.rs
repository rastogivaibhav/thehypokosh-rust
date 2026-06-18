use std::fs;
use std::path::Path;

#[test]
fn distribution_docs_exist() {
    assert!(Path::new("docs/DISTRIBUTION.md").exists());
    let text = fs::read_to_string("docs/DISTRIBUTION.md").unwrap();
    let lower = text.to_lowercase();
    assert!(lower.contains("release bundle"));
    assert!(text.contains("checksums.sha256"));
    assert!(text.contains("Dockerfile"));
    assert!(text.contains("data/"));
    assert!(text.contains("examples/"));
    assert!(text.contains("benchmarks/"));
    assert!(text.contains("-Sign"));
    assert!(text.contains(".zip.asc"));
}

#[test]
fn release_packaging_script_exists() {
    let script = fs::read_to_string("scripts/package-release.ps1").unwrap();
    assert!(script.contains("package-manifest.json"));
    assert!(script.contains("checksums.sha256"));
    assert!(script.contains("checksum_scope"));
    assert!(script.contains("Dockerfile"));
    assert!(script.contains("docker-compose.yml"));
    assert!(script.contains("data"));
    assert!(script.contains("benchmarks"));
    assert!(script.contains("examples"));
    assert!(script.contains("root = \"$packageName-$version\""));
    assert!(script.contains("Remove-Item -LiteralPath $stagingRoot"));
    assert!(script.contains("zip.sha256"));
    assert!(script.contains("THEHYPOKOSH_GPG_KEY_ID"));
    assert!(script.contains("--detach-sign"));
    assert!(script.contains("Compress-Archive"));
}
