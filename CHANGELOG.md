# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Conversion integration tests, including Linux CI jobs that run real ffmpeg encodes and Flip Stage visual tests
- CLI-only builds with `--no-default-features`
- `SHA256SUMS.txt` verification for `vertify update` and the GUI updater

### Changed

- GitHub Releases publish from `vMAJOR.MINOR.PATCH` tags after CI, instead of on every push to `main`
- Probe uses display size after rotation and pixel aspect ratio, and skips attached cover art
- `--audio-mode copy` stream-copies AAC and encodes other codecs to AAC before the encode starts
- Blur fills a downscaled background, then scales it back up
- `--ffmpeg-arg` accepts values that start with `-`
- Flip Stage uses a light theme, a scrollable Settings panel, export progress, and cancel
- Flip Stage copies the ffmpeg command with **Copy cmd**
- `vertify update` replaces both the CLI and GUI binaries next to the running executable
- Documentation, shell completions, and packaging notes now match the current CLI, GUI, installer, and release workflow

### Fixed

- AAC fallback no longer combines `-y` and `-n`, and failed encodes no longer leave a blocking partial file on the CLI path
- Output paths that resolve to the input file are rejected
- Invalid size, CRF, blur, color, suffix, trim, and non-`.mp4` output values fail before ffmpeg runs

## [0.1.1] — 2026-08-18

### Added

- `vertify update` CLI subcommand — checks for a newer GitHub release and replaces the running binary (`--check` for a read-only check)
- GUI update banner — Flip Stage checks for updates on startup and shows a click-to-update strip when a new version is available
- GitHub Releases published automatically on every push to `main` (tag form `v<crate-version>-<short-sha>`)
- **CLI:** `--ffmpeg-arg` passthrough, `--preset`, `--output-dir`, `--suffix`, `--audio-mode`, `--audio-bitrate`, `--map-metadata`, `--start`, `--duration`, `--loglevel`, `--no-faststart`, `--json-plan`, and `--open`
- **GUI:** dry-run command copy, open output folder, custom long-edge input, color presets with validation, reset defaults, target swap, keyboard shortcut help panel, and local persistence for last-used settings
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

[Unreleased]: https://github.com/daylennguyen/vertify/compare/v0.1.1-ae1b686...HEAD
[0.1.1]: https://github.com/daylennguyen/vertify/releases/latest
[0.1.0]: https://github.com/daylennguyen/vertify/releases/tag/v0.1.0
