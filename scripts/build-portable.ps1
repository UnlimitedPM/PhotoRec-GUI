# Construit une archive portable (ZIP) de PhotoRec GUI
# Usage : powershell -ExecutionPolicy Bypass -File scripts/build-portable.ps1
# Prérequis : avoir lancé `npm run tauri build` avant.

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$confPath = Join-Path $root 'src-tauri\tauri.conf.json'
$version = (Get-Content $confPath -Raw | ConvertFrom-Json).version

$release = Join-Path $root 'src-tauri\target\release'
$exe = Join-Path $release 'photorec_gui.exe'
$binaries = Join-Path $release 'binaries'

if (-not (Test-Path $exe)) {
    throw "Binaire introuvable ($exe). Lance d'abord : npm run tauri build"
}
if (-not (Test-Path (Join-Path $binaries '63\cygwin'))) {
    throw "Les binaires PhotoRec sont incomplets. Lance scripts/fetch-photorec.ps1 puis rebuild."
}

$stage = Join-Path $env:TEMP "photorec-portable-$version"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item $exe (Join-Path $stage 'photorec_GUI.exe')
Copy-Item $binaries (Join-Path $stage 'binaries') -Recurse
Copy-Item (Join-Path $root 'README.md') $stage -ErrorAction SilentlyContinue
Copy-Item (Join-Path $root 'LICENSE') $stage -ErrorAction SilentlyContinue

$outDir = Join-Path $release 'bundle\portable'
New-Item -ItemType Directory -Force $outDir | Out-Null
$zip = Join-Path $outDir "photorec_GUI_${version}_x64_portable.zip"
Remove-Item $zip -Force -ErrorAction SilentlyContinue

Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
Remove-Item $stage -Recurse -Force

Write-Host "Archive portable prete : $zip" -ForegroundColor Green
Get-Item $zip | Select-Object Name, @{n = 'MB'; e = { [math]::Round($_.Length / 1MB, 2) } } | Format-Table -AutoSize
