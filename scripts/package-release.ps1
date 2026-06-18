param(
    [string]$OutputDir = (Join-Path (Get-Location) 'dist')
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$crateToml = Join-Path $repoRoot 'Cargo.toml'
$crateLock = Join-Path $repoRoot 'Cargo.lock'
$readme = Join-Path $repoRoot 'README.md'
$license = Join-Path $repoRoot 'LICENSE'
$docsDir = Join-Path $repoRoot 'docs'
$srcDir = Join-Path $repoRoot 'src'
$testsDir = Join-Path $repoRoot 'tests'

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

if (Test-Path $stagingRoot) { Remove-Item -LiteralPath $stagingRoot -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stagingRoot | Out-Null
New-Item -ItemType Directory -Force -Path $artifactRoot | Out-Null

Copy-Item $crateToml (Join-Path $stagingRoot 'Cargo.toml')
Copy-Item $crateLock (Join-Path $stagingRoot 'Cargo.lock')
Copy-Item $readme (Join-Path $stagingRoot 'README.md')
Copy-Item $license (Join-Path $stagingRoot 'LICENSE')
Get-ChildItem -Path $repoRoot -File -Filter '*.md' |
    Where-Object { $_.Name -ne 'README.md' } |
    ForEach-Object { Copy-Item $_.FullName (Join-Path $stagingRoot $_.Name) }
Copy-Item $docsDir -Destination (Join-Path $stagingRoot 'docs') -Recurse -Force
Copy-Item $srcDir -Destination (Join-Path $stagingRoot 'src') -Recurse -Force
Copy-Item $testsDir -Destination (Join-Path $stagingRoot 'tests') -Recurse -Force

$checksums = Get-ChildItem -Path $stagingRoot -Recurse -File |
    Where-Object { $_.FullName -notlike "*$([IO.Path]::GetFileName($checksumPath))*" } |
    Sort-Object FullName |
    ForEach-Object {
        $relative = $_.FullName.Substring($stagingRoot.Length + 1).Replace('\', '/')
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
$archiveHash | Set-Content -Encoding UTF8 (Join-Path $artifactRoot "$packageName-$version.zip.sha256")

Write-Host "Release bundle staged at: $stagingRoot"
Write-Host "Release archive: $zipPath"
Write-Host "Release archive SHA256: $archiveHash"
Write-Host "Manifest: $manifestPath"
Write-Host "Checksums: $checksumPath"
