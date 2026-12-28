#Requires -Version 5.1
param(
    [Parameter(Mandatory = $true)]
    [string]$DestDir
)

$ErrorActionPreference = "Stop"

$PinsPath = Join-Path $PSScriptRoot "ffmpeg-pins.env"
if (-not (Test-Path $PinsPath)) { throw "Missing $PinsPath" }
$Pins = @{}
Get-Content $PinsPath | ForEach-Object {
    if ($_ -match '^\s*#' -or $_ -match '^\s*$') { return }
    $k, $v = $_ -split '=', 2
    $Pins[$k.Trim()] = $v.Trim()
}

function Assert-Sha256 {
    param([string]$Path, [string]$Expected)
    if ([string]::IsNullOrWhiteSpace($Expected)) { return }
    $hash = (Get-FileHash -Path $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($hash -ne $Expected.ToLowerInvariant()) {
        throw "Checksum mismatch for $Path (expected $Expected, got $hash)"
    }
}

New-Item -ItemType Directory -Force -Path $DestDir | Out-Null
$work = Join-Path ([System.IO.Path]::GetTempPath()) ("vertify-ffmpeg-" + [guid]::NewGuid().ToString("n"))
New-Item -ItemType Directory -Force -Path $work | Out-Null

try {
    $release = $Pins["BTBN_RELEASE"]
    $asset = $Pins["WINDOWS_ASSET"]
    $sha = $Pins["WINDOWS_SHA256"]
    $url = "https://github.com/BtbN/FFmpeg-Builds/releases/download/$release/$asset"
    $zip = Join-Path $work "ffmpeg.zip"
    Write-Host "Downloading pinned ffmpeg ($release, windows-x64)..."
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $zip
    Assert-Sha256 -Path $zip -Expected $sha
    Expand-Archive -Path $zip -DestinationPath $work -Force

    $ffmpeg = Get-ChildItem -Path $work -Recurse -Filter ffmpeg.exe | Select-Object -First 1
    if (-not $ffmpeg) { throw "ffmpeg.exe not found in the downloaded archive" }
    $bin = $ffmpeg.Directory.FullName
    Copy-Item -Force (Join-Path $bin "ffmpeg.exe") $DestDir
    Copy-Item -Force (Join-Path $bin "ffprobe.exe") $DestDir
    Get-ChildItem -Path $bin -Filter *.dll -ErrorAction SilentlyContinue | ForEach-Object {
        Copy-Item -Force $_.FullName $DestDir
    }

    $third = Join-Path $DestDir "third_party\ffmpeg"
    New-Item -ItemType Directory -Force -Path $third | Out-Null
    Get-ChildItem -Path $work -Recurse -Include LICENSE,LICENSE.txt,COPYING*,README.txt |
        Select-Object -First 12 |
        ForEach-Object { Copy-Item -Force $_.FullName $third }
    Set-Content -Path (Join-Path $third "SOURCE.txt") -Value @"
FFmpeg (windows-x64 GPL build)
Release: $release
Asset: $asset
$url
https://ffmpeg.org
License: GPL (x264). Vertify invokes ffmpeg as a separate program.
"@
    Write-Host "Vendored ffmpeg into $DestDir"
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
