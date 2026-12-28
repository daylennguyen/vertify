# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Documentation, shell completions, and packaging polish (README accuracy, stale-completion CI check, installer script exit codes).

## [0.1.1] — 2026-08-18

### Added

- `vertify update` CLI subcommand — checks for a newer GitHub release and replaces the running binary (`--check` for a read-only check)
- GUI update banner — Flip Stage checks for updates on startup and shows a click-to-update strip when a new version is available
- GitHub Releases published automatically on every push to `main` (tag form `v<crate-version>-<short-sha>`)
- CLI: `--ffmpeg-arg` passthrough, `--preset`, `--output-dir`, `--suffix`, `--audio-mode`, `--audio-bitrate`, `--map-metadata`, `--start`, `--duration`, `--loglevel`, `--no-faststart`, `--json-plan`, and `--open`
- GUI: dry-run command copy, open output folder, custom long-edge input, color presets with validation, reset defaults, target swap, keyboard shortcut help panel, and local persistence for last-used settings
- Official releases vendor `ffmpeg` and `ffprobe` next to the Vertify binaries — no separate ffmpeg install for zip/installer users
- Windows installer (`VertifySetup-*-windows-x64.exe`): per-user install, Start Menu shortcut, optional PATH
- `VERTIFY_FFMPEG_DIR` override, plus lookup next to the executable (`./`, `./ffmpeg/`, `./bin/`) before PATH

## [0.1.0] — 2026-08-17

First public release.

### Added

- CLI (`vertify`) that converts landscape 16:9 video to 9:16 and portrait 9:16 video to 16:9 **without cropping**
- Auto-detect target orientation, or force `--to 9:16` / `--to 16:9`
- Fill empty space with a blurred copy of the clip (`--fill blur`) or solid color bars (`--fill color`)
- Desktop Flip Stage GUI (`vertify-gui`) with drag-and-drop, live letterbox preview, and keyboard shortcuts
- `--dry-run` to print the ffmpeg command without encoding
- Shell completions for bash, zsh, fish, PowerShell, and Elvish (`--completions`)
- Audio stream-copy with automatic AAC fallback when the container rejects copy
- `install.sh` / `install.ps1` one-shot installers

[0.1.1]: https://github.com/daylennguyen/vertify/releases/latest
[0.1.0]: https://github.com/daylennguyen/vertify/releases/tag/v0.1.0
