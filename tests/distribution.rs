use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use tempfile::tempdir;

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

#[test]
fn cargo_manifest_excludes_generated_artifacts() {
    let cargo_toml = fs::read_to_string("Cargo.toml").unwrap();
    assert!(cargo_toml.contains("tmp-data/**"));
    assert!(cargo_toml.contains("proof-memory/**"));
    assert!(cargo_toml.contains("proof-reports/**"));
    assert!(cargo_toml.contains("docker-*-memory/**"));
    assert!(cargo_toml.contains("docker-*-reports/**"));
}

#[test]
fn package_manifest_paths_are_bundle_relative() {
    let root = tempdir().unwrap();
    let output_dir = root.path().join("dist");
    let status = Command::new("powershell")
        .args([
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            "scripts/package-release.ps1",
            "-OutputDir",
        ])
        .arg(&output_dir)
        .status()
        .expect("package script should run");
    assert!(status.success(), "package script should succeed");

    let manifest = output_dir.join("thehypokosh-core-1.0.0/package-manifest.json");
    let bytes = fs::read(&manifest).expect("manifest should exist");
    let text = String::from_utf8(bytes).expect("manifest should be utf-8");
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let value: Value = serde_json::from_str(text).expect("manifest should parse");
    let checksums = value["checksums"]
        .as_array()
        .expect("checksums should be array");
    assert!(!checksums.is_empty(), "manifest should include checksums");
    for entry in checksums {
        let path = entry["path"]
            .as_str()
            .expect("checksum path should be string");
        assert!(!path.starts_with('/'), "path should be relative: {path}");
        assert!(!path.starts_with('\\'), "path should be relative: {path}");
        assert!(
            !path.contains(":/"),
            "path should not look absolute: {path}"
        );
        assert!(
            !path.contains(":\\\\"),
            "path should not look absolute: {path}"
        );
        assert!(
            !path.contains("tmp-data"),
            "path should not leak build dir: {path}"
        );
    }
}
