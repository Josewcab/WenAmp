$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$tauriDir = Join-Path $root "src-tauri"
$distDir = Join-Path $root "dist\WenVox"

# Ensure cargo is on PATH
$env:Path = [System.Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path", "User")

Write-Host "==> Compiling WenVox (release, stripped local path metadata)..."
$remapFlags = "--remap-path-prefix=$root=/wenvox"
if ($env:USERPROFILE) {
    $remapFlags += " --remap-path-prefix=$env:USERPROFILE=/user"
}
$env:RUSTFLAGS = $remapFlags
Push-Location $tauriDir
try {
    & cargo build --release --offline
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$exeSrc = Join-Path $tauriDir "target\release\wenvox.exe"
if (-not (Test-Path $exeSrc)) {
    throw "Release executable not found at $exeSrc"
}

Write-Host "==> Updating portable package at $distDir (preserving data/, media/, and cached bin/yt-dlp/)..."
New-Item -ItemType Directory -Path $distDir -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $distDir "data") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $distDir "media") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $distDir "skins") -Force | Out-Null

Copy-Item -Path $exeSrc -Destination (Join-Path $distDir "WenVox.exe") -Force
Remove-Item -Path (Join-Path $distDir "skins\winamp-classic.css"), (Join-Path $distDir "skins\winamp-amber.css") -ErrorAction SilentlyContinue
Copy-Item -Path (Join-Path $root "skins\*.css") -Destination (Join-Path $distDir "skins\") -Force
if (Test-Path (Join-Path $root "SKINS_GUIDE.md")) {
    Copy-Item -Path (Join-Path $root "SKINS_GUIDE.md") -Destination (Join-Path $distDir "skins\SKINS_GUIDE.md") -Force
}
if (Test-Path (Join-Path $root "SKINS_GUIDE.en.md")) {
    Copy-Item -Path (Join-Path $root "SKINS_GUIDE.en.md") -Destination (Join-Path $distDir "skins\SKINS_GUIDE.en.md") -Force
}

$localYtdlp = Join-Path $root "bin\yt-dlp"
$distYtdlpExe = Join-Path $distDir "bin\yt-dlp\yt-dlp.exe"
if (Test-Path (Join-Path $localYtdlp "yt-dlp.exe")) {
    if (-not (Test-Path $distYtdlpExe)) {
        New-Item -ItemType Directory -Path (Join-Path $distDir "bin") -Force | Out-Null
        Copy-Item -Path $localYtdlp -Destination (Join-Path $distDir "bin\yt-dlp") -Recurse -Force
        Write-Host "==> Bundled local bin/yt-dlp/"
    } else {
        Write-Host "==> Kept existing dist/WenVox/bin/yt-dlp/ (avoids Defender re-scan)"
    }
} else {
    Write-Warning "bin/yt-dlp/yt-dlp.exe not found; WenVox.exe will use yt-dlp from system PATH."
}

$portableMarker = Join-Path $distDir "portable.txt"
if (-not (Test-Path $portableMarker)) {
    Set-Content -Path $portableMarker -Value "Portable mode enabled: data/ and media/ stay inside this folder." -Encoding UTF8
}

$exeInfo = Get-Item (Join-Path $distDir "WenVox.exe")
Write-Host ("==> Done! Portable WenVox ready at: {0} (WenVox.exe = {1:N2} MB)" -f $distDir, ($exeInfo.Length / 1MB))
