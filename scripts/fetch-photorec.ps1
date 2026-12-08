# Télécharge PhotoRec pour Windows et prépare le dossier src-tauri/binaries
# Usage : powershell -ExecutionPolicy Bypass -File scripts/fetch-photorec.ps1
#
# PhotoRec est distribué par Christophe Grenier (https://www.cgsecurity.org).
# Le dossier binaries/ n'est pas versionné : ce script le reconstruit.

$ErrorActionPreference = 'Stop'

$version = '7.2'
$url = "https://www.cgsecurity.org/testdisk-$version.win64.zip"
$root = Split-Path -Parent $PSScriptRoot
$binDir = Join-Path $root 'src-tauri\binaries'
$tmp = Join-Path $env:TEMP "photorec-fetch-$([guid]::NewGuid())"

Write-Host "Téléchargement de TestDisk/PhotoRec $version..." -ForegroundColor Cyan
New-Item -ItemType Directory -Force $tmp | Out-Null
Invoke-WebRequest -Uri $url -OutFile (Join-Path $tmp 'td.zip') -UseBasicParsing
Expand-Archive -Path (Join-Path $tmp 'td.zip') -DestinationPath (Join-Path $tmp 'x') -Force

$src = Join-Path $tmp "x\testdisk-$version"
if (-not (Test-Path (Join-Path $src 'photorec_win.exe'))) {
    throw "photorec_win.exe introuvable dans l'archive."
}

New-Item -ItemType Directory -Force $binDir | Out-Null

Copy-Item (Join-Path $src 'photorec_win.exe') (Join-Path $binDir 'photorec-x86_64-pc-windows-msvc.exe') -Force

# DLL Cygwin dont dépend PhotoRec (voir dumpbin /dependents)
$dlls = @(
    'cyggcc_s-seh-1.dll',
    'cygwin1.dll',
    'cygewf-2.dll',
    'cygiconv-2.dll',
    'cygjpeg-8.dll',
    'cygncursesw-10.dll',
    'cygz.dll'
)
foreach ($dll in $dlls) { Copy-Item (Join-Path $src $dll) (Join-Path $binDir $dll) -Force }

# Indispensable : base terminfo de ncurses, sinon PhotoRec affiche
# "The terminfo file '63\cygwin' is missing." et quitte immédiatement.
Copy-Item (Join-Path $src '63') (Join-Path $binDir '63') -Recurse -Force

Copy-Item (Join-Path $src 'COPYING.txt') (Join-Path $binDir 'PHOTOREC-COPYING.txt') -Force
Copy-Item (Join-Path $src 'readme.txt') (Join-Path $binDir 'PHOTOREC-README.txt') -Force

Remove-Item $tmp -Recurse -Force

Write-Host "OK : binaires PhotoRec prêts dans src-tauri\\binaries" -ForegroundColor Green
Get-ChildItem $binDir | Select-Object Name, Length | Format-Table -AutoSize
