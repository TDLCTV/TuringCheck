# Builds TuringCheck, then writes the portable package (zip) and the installer (needs Inno Setup 6)
# in the folder of the version: dist/<version>/, or dist/nightly/<name>/ for a nightly.
# Usage: powershell -ExecutionPolicy Bypass -File tools/package.ps1 [-SkipBuild]
param([switch]$SkipBuild)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# The version is the one of the Cargo workspace.
$match = Select-String -Path 'Cargo.toml' -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $match) { throw 'Version not found in Cargo.toml' }
$version = $match.Matches[0].Groups[1].Value
# A nightly (tools/nightly.ps1) is built and named with its full name.
if ($env:TURINGCHECK_NIGHTLY) { $version = $env:TURINGCHECK_NIGHTLY }

# The programs given to others must not carry the folders of the machine that built them.
# C libraries (aws-lc) write their full path in the program and ignore the Rust option below:
# the dependencies are read from a folder whose path names nobody.
$cargoHome = Join-Path $env:PUBLIC 'turingcheck-build\cargo'
New-Item -ItemType Directory -Force $cargoHome | Out-Null
$env:CARGO_HOME = $cargoHome
$env:CARGO_ENCODED_RUSTFLAGS = @(
    "--remap-path-prefix=$cargoHome=cargo",
    "--remap-path-prefix=$root=.",
    "--remap-path-prefix=$env:USERPROFILE=home",
    '-Clink-arg=/PDBALTPATH:%_PDB%'
) -join [char]0x1f
# The work folder can carry the name of the PC.
if ($env:CARGO_TARGET_DIR) { $env:CARGO_ENCODED_RUSTFLAGS += "$([char]0x1f)--remap-path-prefix=$env:CARGO_TARGET_DIR=target" }

if (-not $SkipBuild) {
    cargo build --release -p turingcheck -p turingcheck-mcp
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
}

$bin = if ($env:CARGO_TARGET_DIR) { Join-Path $env:CARGO_TARGET_DIR 'release' } else { 'target\release' }
# With -SkipBuild, the programs already there must be the ones asked for: a nightly must not leave as a release, nor the reverse.
$code = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Join-Path (Resolve-Path $bin) 'turingcheck.exe')))
$right = if ($env:TURINGCHECK_NIGHTLY) { $code.Contains($env:TURINGCHECK_NIGHTLY) } else { $code -notmatch '\d-nightly\.\d{8}' }
if (-not $right -or -not $code.Contains($version)) { throw "The program already built is not ${version}: build again without -SkipBuild" }
# Nothing leaves with the name of the Windows account that built it.
foreach ($exe in 'turingcheck.exe', 'turingcheck-mcp.exe') {
    $bytes = [IO.File]::ReadAllBytes((Join-Path (Resolve-Path $bin) $exe))
    foreach ($text in [Text.Encoding]::ASCII.GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes)) {
        if ($text -match ('[\\/]Users[\\/]+' + [regex]::Escape($env:USERNAME) + '\b')) { throw "$exe contains the folder of the account that built it" }
    }
}

$name = "TuringCheck-$version-windows-x64"
$out = Join-Path $root $(if ($env:TURINGCHECK_NIGHTLY) { "dist\nightly\$version" } else { "dist\$version" })
$stage = Join-Path $out $name
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item "$bin\turingcheck.exe" (Join-Path $stage 'TuringCheck.exe')
Copy-Item "$bin\turingcheck-mcp.exe" (Join-Path $stage 'turingcheck-mcp.exe')
foreach ($doc in 'README.md', 'README.fr.md', 'CHANGELOG.md', 'LICENSE', 'docs\MCP.md') {
    if (Test-Path $doc) {
        $target = Join-Path $stage $doc
        New-Item -ItemType Directory -Force (Split-Path -Parent $target) | Out-Null
        Copy-Item $doc $target
    }
}

$zip = Join-Path $out "$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip
# Installer, from the same files as the portable package.
$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if ($iscc) {
    & $iscc /Qp "/DMyVersion=$version" "/DStage=$stage" "/O$out" 'installer\turingcheck.iss'
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }
    $setup = "TuringCheck-$version-setup.exe"
    $setupHash = (Get-FileHash (Join-Path $out $setup) -Algorithm SHA256).Hash
    "$setupHash  $setup" | Out-File -Encoding ascii (Join-Path $out "$setup.sha256")
    Write-Output "Installer: $(Join-Path $out $setup)"
} else {
    Write-Warning 'Inno Setup 6 not found: the installer was not built.'
}

Remove-Item -Recurse -Force $stage

$hash = (Get-FileHash $zip -Algorithm SHA256).Hash
"$hash  $name.zip" | Out-File -Encoding ascii (Join-Path $out "$name.zip.sha256")
Write-Output "Package: $zip"
Write-Output "SHA-256: $hash"
