$ErrorActionPreference = "Stop"

$projectRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $projectRoot

function Assert-CommandExists([string]$commandName, [string]$installHint) {
  if (-not (Get-Command $commandName -ErrorAction SilentlyContinue)) {
    throw @"
Missing required command: $commandName

$installHint
"@
  }
}

Assert-CommandExists "npm" "Install Node.js LTS from https://nodejs.org/en/download"
Assert-CommandExists "cargo" "Install Rust from https://www.rust-lang.org/tools/install, then restart terminal."
Assert-CommandExists "rustc" "Rust compiler not found. Reinstall Rust via rustup and restart terminal."

Write-Host "Building frontend..."
npm run build
if ($LASTEXITCODE -ne 0) {
  throw "Frontend build failed."
}

Write-Host "Building Tauri app (no installer bundles)..."
npx tauri build --no-bundle
if ($LASTEXITCODE -ne 0) {
  throw "Tauri build failed."
}

$releaseDir = Join-Path $projectRoot "src-tauri\target\release"
$exeCandidates = Get-ChildItem -Path $releaseDir -Filter "*.exe" -File |
  Where-Object { $_.Name -notmatch "^(.*-build-script-build|.*_lib)\.exe$" }

if (-not $exeCandidates -or $exeCandidates.Count -eq 0) {
  throw "Portable EXE not found in: $releaseDir"
}

$exePath = ($exeCandidates | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName

$portableDir = Join-Path $projectRoot "portable"
if (Test-Path $portableDir) {
  Remove-Item $portableDir -Recurse -Force
}
New-Item -Path $portableDir -ItemType Directory | Out-Null

$targetExe = Join-Path $portableDir "Chrome-Cleanup-Portable.exe"
Copy-Item $exePath $targetExe -Force

$readmeText = @"
Chrome Cleanup Portable
=======================

How to use:
1. Copy this folder to any Windows machine.
2. Run Chrome-Cleanup-Portable.exe
3. Close Chrome before cleaning for best results.

Notes:
- This is a portable EXE build (no installer).
- Microsoft WebView2 Runtime is required on the target machine.
"@

Set-Content -Path (Join-Path $portableDir "README.txt") -Value $readmeText -Encoding UTF8

$zipPath = Join-Path $projectRoot "portable\Chrome-Cleanup-Portable.zip"
if (Test-Path $zipPath) {
  Remove-Item $zipPath -Force
}
Compress-Archive -Path "$portableDir\*" -DestinationPath $zipPath

Write-Host ""
Write-Host "Portable EXE created:"
Write-Host " - $targetExe"
Write-Host "Zip package created:"
Write-Host " - $zipPath"
