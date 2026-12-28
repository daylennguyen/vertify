# Windows installer

Official releases build `VertifySetup-<version>-<short-sha>-windows-x64.exe` with [Inno Setup](https://jrsoftware.org/isinfo.php) from [`vertify.iss`](vertify.iss).

## What it installs

| Item | Details |
|---|---|
| Install location | `%LOCALAPPDATA%\Programs\Vertify` |
| Privileges | Per-user install, no admin prompt |
| Binaries | `vertify.exe`, `vertify-gui.exe`, `ffmpeg.exe`, and `ffprobe.exe` |
| Shortcuts | Start menu entry; optional desktop shortcut |
| PATH | Optional and checked by default |

Users do **not** need a separate ffmpeg install.

## Build locally

Run these commands in PowerShell from the repository root:

```powershell
# Install Inno Setup
choco install innosetup

# Build the Vertify binaries
cargo build --release --locked --bins

# Fill the payload folder
scripts\vendor-ffmpeg.ps1 -DestDir installer\windows\payload
Copy-Item target\release\vertify.exe, target\release\vertify-gui.exe -Destination installer\windows\payload\

# Compile the installer
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\windows\vertify.iss
```

The finished installer is written to `installer\windows\Output\`.

## Version and payload

- CI passes the crate version and short commit as `MyAppVersion`.
- A local compile without `/DMyAppVersion=...` uses the fallback version in `vertify.iss`.
- `payload/` is gitignored. CI fills it during a release.
