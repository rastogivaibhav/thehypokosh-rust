param(
    [string]$OutputDir = (Join-Path (Get-Location) 'dist'),
    [switch]$Sign,
    [string]$GpgKeyId = $env:THEHYPOKOSH_GPG_KEY_ID
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$crateToml = Join-Path $repoRoot 'Cargo.toml'
$crateLock = Join-Path $repoRoot 'Cargo.lock'
$readme = Join-Path $repoRoot 'README.md'
$license = Join-Path $repoRoot 'LICENSE'
$benchmarksDir = Join-Path $repoRoot 'benchmarks'
$docsDir = Join-Path $repoRoot 'docs'
$dataDir = Join-Path $repoRoot 'data'
$examplesDir = Join-Path $repoRoot 'examples'
$srcDir = Join-Path $repoRoot 'src'
$testsDir = Join-Path $repoRoot 'tests'
$dockerfile = Join-Path $repoRoot 'Dockerfile'
$dockerCompose = Join-Path $repoRoot 'docker-compose.yml'
$dockerIgnore = Join-Path $repoRoot '.dockerignore'

if (-not (Test-Path $crateToml)) { throw 'Cargo.toml not found.' }
if (-not (Test-Path $crateLock)) { throw 'Cargo.lock not found.' }
if (-not (Test-Path $readme)) { throw 'README.md not found.' }
if (-not (Test-Path $license)) { throw 'LICENSE not found.' }

$packageName = 'thehypokosh-core'
$version = ((Select-String -Path $crateToml -Pattern '^version\s*=\s*"(.*)"$').Matches.Groups[1].Value)
if (-not $version) { throw 'Unable to determine crate version from Cargo.toml.' }

$stagingRoot = Join-Path $OutputDir "$packageName-$version"
$artifactRoot = Join-Path $OutputDir 'artifacts'
$manifestPath = Join-Path $stagingRoot 'package-manifest.json'
$checksumPath = Join-Path $stagingRoot 'checksums.sha256'
$zipPath = Join-Path $artifactRoot "$packageName-$version.zip"
$zipChecksumPath = Join-Path $artifactRoot "$packageName-$version.zip.sha256"

if (Test-Path $stagingRoot) { Remove-Item -LiteralPath $stagingRoot -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stagingRoot | Out-Null
New-Item -ItemType Directory -Force -Path $artifactRoot | Out-Null
$stagingRootAbs = (Resolve-Path $stagingRoot).Path

Copy-Item $crateToml (Join-Path $stagingRoot 'Cargo.toml')
Copy-Item $crateLock (Join-Path $stagingRoot 'Cargo.lock')
Copy-Item $readme (Join-Path $stagingRoot 'README.md')
Copy-Item $license (Join-Path $stagingRoot 'LICENSE')
if (Test-Path $dockerfile) { Copy-Item $dockerfile (Join-Path $stagingRoot 'Dockerfile') }
if (Test-Path $dockerCompose) { Copy-Item $dockerCompose (Join-Path $stagingRoot 'docker-compose.yml') }
if (Test-Path $dockerIgnore) { Copy-Item $dockerIgnore (Join-Path $stagingRoot '.dockerignore') }
if (Test-Path $benchmarksDir) { Copy-Item $benchmarksDir -Destination (Join-Path $stagingRoot 'benchmarks') -Recurse -Force }
Get-ChildItem -Path $repoRoot -File -Filter '*.md' |
    Where-Object { $_.Name -ne 'README.md' } |
    ForEach-Object { Copy-Item $_.FullName (Join-Path $stagingRoot $_.Name) }
Copy-Item $docsDir -Destination (Join-Path $stagingRoot 'docs') -Recurse -Force
if (Test-Path $dataDir) {
    Copy-Item $dataDir -Destination (Join-Path $stagingRoot 'data') -Recurse -Force
}
if (Test-Path $examplesDir) {
    Copy-Item $examplesDir -Destination (Join-Path $stagingRoot 'examples') -Recurse -Force
}
Copy-Item $srcDir -Destination (Join-Path $stagingRoot 'src') -Recurse -Force
Copy-Item $testsDir -Destination (Join-Path $stagingRoot 'tests') -Recurse -Force

$checksums = Get-ChildItem -Path $stagingRoot -Recurse -File |
    Where-Object { $_.FullName -notlike "*$([IO.Path]::GetFileName($checksumPath))*" } |
    Sort-Object FullName |
    ForEach-Object {
        $relative = $_.FullName.Substring($stagingRootAbs.Length + 1).Replace('\', '/')
        $hash = (Get-FileHash -Algorithm SHA256 $_.FullName).Hash.ToLowerInvariant()
        [pscustomobject]@{ path = $relative; sha256 = $hash; bytes = $_.Length }
    }

$manifest = [pscustomobject]@{
    package = $packageName
    version = $version
    root = "$packageName-$version"
    created_utc = (Get-Date).ToUniversalTime().ToString("o")
    checksum_scope = "release payload files excluding package-manifest.json and checksums.sha256; archive checksum is emitted separately"
    checksums = $checksums
}

$manifest | ConvertTo-Json -Depth 8 | Set-Content -Encoding UTF8 $manifestPath
$checksums | ForEach-Object { "$($_.sha256)  $($_.path)" } | Set-Content -Encoding UTF8 $checksumPath

if (Test-Path $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
Compress-Archive -Path (Join-Path $stagingRoot '*') -DestinationPath $zipPath -CompressionLevel Optimal
$archiveHash = (Get-FileHash -Algorithm SHA256 $zipPath).Hash.ToLowerInvariant()
$archiveHash | Set-Content -Encoding UTF8 $zipChecksumPath

if ($Sign) {
    $gpg = Get-Command gpg -ErrorAction SilentlyContinue
    if (-not $gpg) {
        throw 'Release signing requested, but gpg was not found on PATH.'
    }
    if (-not $GpgKeyId) {
        throw 'Release signing requested, but no key id was provided. Pass -GpgKeyId or set THEHYPOKOSH_GPG_KEY_ID.'
    }

    $zipSignaturePath = "$zipPath.asc"
    $checksumSignaturePath = "$zipChecksumPath.asc"
    if (Test-Path $zipSignaturePath) { Remove-Item -LiteralPath $zipSignaturePath -Force }
    if (Test-Path $checksumSignaturePath) { Remove-Item -LiteralPath $checksumSignaturePath -Force }

    & $gpg.Path --batch --yes --local-user $GpgKeyId --armor --detach-sign --output $zipSignaturePath $zipPath
    if ($LASTEXITCODE -ne 0) { throw 'Failed to sign release archive.' }
    & $gpg.Path --batch --yes --local-user $GpgKeyId --armor --detach-sign --output $checksumSignaturePath $zipChecksumPath
    if ($LASTEXITCODE -ne 0) { throw 'Failed to sign release archive checksum.' }
}

Write-Host "Release bundle staged at: $stagingRoot"
Write-Host "Release archive: $zipPath"
Write-Host "Release archive SHA256: $archiveHash"
if ($Sign) {
    Write-Host "Release archive signature: $zipPath.asc"
    Write-Host "Release checksum signature: $zipChecksumPath.asc"
}
Write-Host "Manifest: $manifestPath"
Write-Host "Checksums: $checksumPath"
