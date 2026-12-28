<p align="center">
  <img src="assets/logo.svg" alt="vertify" width="120" height="120">
</p>

<h1 align="center">vertify</h1>

<p align="center">
  <strong>Flip 16:9 ↔ 9:16 video without cropping.</strong><br>
  The whole frame stays. Blurred or solid bars fill the rest.
</p>

<p align="center">
  <a href="https://github.com/daylennguyen/vertify/actions/workflows/ci.yml"><img src="https://github.com/daylennguyen/vertify/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/daylennguyen/vertify/releases/latest"><img src="https://img.shields.io/github/v/release/daylennguyen/vertify" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-stable-orange.svg" alt="Rust"></a>
  <a href="https://ffmpeg.org/"><img src="https://img.shields.io/badge/ffmpeg-bundled-green.svg" alt="ffmpeg bundled"></a>
  <a href="https://github.com/daylennguyen/vertify/stargazers"><img src="https://img.shields.io/github/stars/daylennguyen/vertify?style=social" alt="Stars"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#cli">CLI</a> ·
  <a href="#gui-flip-stage">GUI</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#faq">FAQ</a>
</p>

---

Social platforms want **9:16**. Your camera, screen recording, or talk is **16:9**. Cropping throws away half the picture. vertify letterboxes instead: the original frame is scaled to fit, and the empty space is filled with a blurred copy of the same clip (the look used by Reels / Shorts / TikTok) or a solid color.

Landscape in → 9:16 out. Portrait in → 16:9 out. Or force a direction.

<p align="center">
  <img src="assets/demo-flip.svg" alt="Landscape 16:9 letterboxed into 9:16 with blur bars, never cropped" width="720">
</p>

<p align="center">
  <img src="assets/screenshots/idle_stage.png" alt="vertify Flip Stage idle — drop a video onto the phone frame" width="720">
  <br>
  <em>Flip Stage GUI — drop a clip, preview the letterbox, export.</em>
</p>

## Why vertify

| | Crop to 9:16 | Manual ffmpeg | **vertify** |
|---|---|---|---|
| Keeps the whole frame | No | If you write the filter | **Yes** |
| Blurred background bars | DIY | Long `filter_complex` | `--fill blur` |
| Solid color bars | DIY | `pad=` + color | `--fill color --color white` |
| Auto landscape ↔ portrait | No | Probe first | Default |
| Dry-run the exact command | No | You *are* the command | `--dry-run` |
| Desktop preview | No | No | `vertify-gui` |

You still need [ffmpeg](https://ffmpeg.org) **only if you build from source**. Official installers and release archives already include `ffmpeg` and `ffprobe` next to the Vertify binaries.

## Install

Push a `vMAJOR.MINOR.PATCH` tag (matching `Cargo.toml`) to publish a [GitHub Release](https://github.com/daylennguyen/vertify/releases/latest) after CI passes. Each release includes a Windows installer, a portable zip, and macOS/Linux archives with ffmpeg bundled, plus `SHA256SUMS.txt`.

Official archives are currently published for **Windows x64**, **Linux x64**, and **macOS Apple Silicon**. Archive names look like `vertify-v<version>-<short-sha>-<platform>`.

### Windows (recommended)

1. Download **`VertifySetup-*-windows-x64.exe`** from the [latest release](https://github.com/daylennguyen/vertify/releases/latest).
2. Run the installer. It puts Vertify in `%LOCALAPPDATA%\Programs\Vertify` (no admin prompt) together with ffmpeg.
3. Launch **Vertify** from the Start menu, or run `vertify` in a terminal if you left PATH checked.

Portable option: unzip `vertify-*-windows-x64.zip` and keep `vertify.exe`, `vertify-gui.exe`, `ffmpeg.exe`, and `ffprobe.exe` in the **same folder**. Double-click `vertify-gui.exe`. Do not scatter those files.

ffmpeg is **bundled**. You do not need `winget install ffmpeg`.

### macOS and Linux

Download the archive for your platform from the [latest release](https://github.com/daylennguyen/vertify/releases/latest), unpack it, and run `./vertify-gui` or `./vertify`. ffmpeg is inside that folder.

```sh
# example — the folder name includes the crate version and short commit
tar -xzf vertify-v0.1.1-<short-sha>-macos-arm64.tar.gz
cd vertify-v0.1.1-<short-sha>-macos-arm64
./vertify-gui
```

Linux users download the `linux-x64` tarball the same way. Move the whole folder somewhere stable (e.g. `~/Applications/vertify`) rather than copying a single binary.

### From source (Rust)

Building with Cargo does **not** vendor ffmpeg. Install it yourself, or point Vertify at a folder that contains `ffmpeg` / `ffprobe`:

```sh
# macOS
brew install ffmpeg

# Ubuntu / Debian
sudo apt install ffmpeg

# Windows (winget) — only needed for cargo/source builds
winget install Gyan.FFmpeg
```

```sh
cargo install --git https://github.com/daylennguyen/vertify --locked
# or
git clone https://github.com/daylennguyen/vertify.git
cd vertify
./install.sh          # Unix
.\install.ps1         # Windows
```

Unix prefix install (default `~/.local/bin`) also expects ffmpeg on `PATH`:

```sh
make install
```

CLI-only build (no GUI dependencies):

```sh
cargo build --release --locked --bin vertify --no-default-features
```

Override the search path: `VERTIFY_FFMPEG_DIR=/path/to/ffmpeg-bin vertify talk.mp4`.

### Shell completions

```sh
# bash
vertify --completions bash > /etc/bash_completion.d/vertify
# zsh
vertify --completions zsh  > "${fpath[1]}/_vertify"
# fish
vertify --completions fish > ~/.config/fish/completions/vertify.fish
# PowerShell
vertify --completions powershell >> $PROFILE
```

Checked-in copies live in [`completions/`](completions/).

## Quick start

```sh
# Auto: 16:9 in → 9:16 out (talk_vertical.mp4)
#       9:16 in → 16:9 out (talk_horizontal.mp4)
vertify talk.mp4

# Force vertical, social-style blur
vertify talk.mp4 --to 9:16 --fill blur

# White bars, 4K-class long edge, fastest encode (larger file)
vertify talk.mp4 --fill color --color white --size 3840 --fast

# Plan as JSON without encoding
vertify talk.mp4 --to 9:16 --json-plan

# See the ffmpeg command without running it
vertify talk.mp4 --dry-run
```

<p align="center">
  <img src="assets/screenshots/cli-convert.png" alt="Terminal session converting talk.mp4 to talk_vertical.mp4" width="720">
  <br>
  <em>CLI — <code>vertify talk.mp4</code> writes <code>talk_vertical.mp4</code> next to the source.</em>
</p>

Open the GUI:

```sh
vertify-gui
# or
cargo run --release --bin vertify-gui
```

## CLI

```
vertify [OPTIONS] <INPUT> [OUTPUT]
vertify update [--check]
```

If `OUTPUT` is omitted, vertify writes `<stem>_vertical.mp4` or `<stem>_horizontal.mp4` next to the input. Output files must use the `.mp4` extension. Vertify refuses to write over the input file.

| Flag | Default | Description |
|------|---------|-------------|
| `-t, --to <auto\|9:16\|16:9>` | `auto` | Target aspect. `auto` flips orientation. Aliases: `vertical`, `horizontal` |
| `-f, --fill <blur\|color>` | `blur` | Empty-space fill |
| `--size <px>` | `1920` | Long edge of the output canvas (1920 = 1080p-class). Range: 2–8192 |
| `--color <name/hex>` | `black` | Bar color for `--fill color` (`black`, `white`, `red`, `green`, `blue`, `gray`/`grey`, or `#RRGGBB`) |
| `--blur <n>` | `40` | Blur strength for `--fill blur`. Range: 1–1024; clamped to the canvas |
| `--preset <preset>` | — | x264 preset (`ultrafast`…`placebo`), overrides `--fast` |
| `--crf <n>` | `21` | x264 quality (lower = better; 18–28 is the usual range). Range: 0–51 |
| `--fast` | off | `ultrafast` preset (larger file) |
| `--output-dir <dir>` | — | Directory for autogenerated output files (ignored when `OUTPUT` is set) |
| `--suffix <text>` | — | Extra suffix for autogenerated output name (no path separators) |
| `-y, --overwrite` | off | Replace an existing output file |
| `--audio-mode <copy\|aac\|none>` | `copy` | Copy AAC audio, force AAC, or drop audio. Non-AAC sources are encoded to AAC in `copy` mode |
| `--audio-bitrate <rate>` | `192k` | AAC bitrate when audio is encoded |
| `--start <time>` | — | Seek into the source before encoding |
| `--duration <time>` | — | Encode only the specified duration |
| `--map-metadata` | off | Copy source metadata into output |
| `--loglevel <quiet\|error\|warning\|info>` | `warning` | ffmpeg log verbosity |
| `--ffmpeg-arg <arg>` | — | Pass extra ffmpeg args (repeatable). Hyphen values work: `--ffmpeg-arg -pix_fmt --ffmpeg-arg yuv420p` |
| `--no-faststart` | off | Disable `+faststart` |
| `--dry-run` | off | Print the ffmpeg command; do not encode |
| `--json-plan` | off | Print resolved conversion plan as JSON and exit |
| `--open` | off | Open output file after successful encode |
| `update [--check]` | — | Check for and install a newer release (`--check` only reports availability) |
| `--completions <shell>` | — | Write completions to stdout (`bash`, `zsh`, `fish`, `powershell`, `elvish`) |

Notes:

- Square input requires an explicit `--to 9:16` or `--to 16:9`.
- Phone clips with rotation metadata are oriented from their display size, not the stored width and height.
- If the input already matches the target aspect, vertify warns and re-encodes.
- `--audio-mode copy` stream-copies AAC. Other codecs are encoded to AAC at `--audio-bitrate` so the MP4 stays widely playable.
- Output is H.264 (`libx264`) in MP4 with `+faststart` for web playback.
- Canvas dimensions are forced even so x264 is happy.
- The CLI writes through a temporary file and renames it on success, so a failed or cancelled encode does not replace a previous output.

```sh
vertify --help
vertify --version
```

## GUI (Flip Stage)

A small desktop app for people who want to *see* the letterbox before committing an encode.

```sh
cargo run --release --bin vertify-gui
```

<p align="center">
  <img src="assets/screenshots/ready_blur_goblin.png" alt="Flip Stage showing a goblin rollerblade clip letterboxed from landscape into 9:16 with blurred top and bottom bars" width="720">
</p>

- Drop a clip onto the phone frame, or click **Open…** / press `O` to open.
- The stage shows a letterboxed preview (blur or solid fill).
- Click **Export** (or the frame, `Enter`, or `Space`) to encode.
- **Copy cmd** copies the ffmpeg command for the current settings.
- Open **Settings** (or `,`) for target, long edge, blur or color, CRF, fast encode, and overwrite. `Esc` closes it.
- `?` or Shift+`?` opens a keyboard shortcuts panel.
- Settings include custom long-edge input, target swap, reset-to-defaults, and a scrollable side panel.
- During encode, the stage shows progress. **Cancel** or `Esc` stops ffmpeg.
- After export, **Reveal** opens the file, **Open folder** opens the output directory, and **Flip another** clears the stage.
- Hover any control for a tooltip. The status line under the brand adds detail on hover.

<p align="center">
  <img src="assets/screenshots/backstage_open.png" alt="Flip Stage Settings panel with target, size, blur, and quality controls" width="720">
</p>

<p align="center">
  <img src="assets/screenshots/done_overlay.png" alt="Flip Stage after export, with Reveal, Open folder, and Flip another" width="720">
</p>

### Visual tests

```sh
cargo test --test gui_visual -- --test-threads=1
```

Snapshots live in `tests/snapshots/`. Use a single test thread — wgpu snapshot rendering is not safe to parallelize. After intentional UI changes:

```sh
# Unix
UPDATE_SNAPSHOTS=true cargo test --test gui_visual -- --test-threads=1

# PowerShell
$env:UPDATE_SNAPSHOTS="true"; cargo test --test gui_visual -- --test-threads=1
```

README screenshots live in `assets/screenshots/` and are captured from the running app. They are separate from the visual-test baselines.

## How it works

1. **Probe** the input with `ffprobe` (display width and height after rotation and pixel aspect ratio, duration, chosen video stream, audio codec).
2. **Resolve** the target: landscape → 9:16, portrait → 16:9, unless `--to` is set.
3. **Size** a canvas whose long edge is `--size` and whose aspect is 9:16 or 16:9 (even pixels).
4. **Filter**
   - **Blur:** split the video, scale+crop a downscaled copy to fill the canvas, `boxblur`, scale back up, scale the original to *fit*, overlay centered.
   - **Color:** scale to fit, `pad` with the chosen color.
5. **Encode** `libx264` (`veryfast`, or `ultrafast` with `--fast`). Copy AAC audio, or encode other codecs to AAC. `-movflags +faststart`.

`--dry-run` prints that ffmpeg command so you can paste, tweak, or learn from it.

vertify does **not** link against ffmpeg. It is a MIT-licensed Rust frontend. ffmpeg is a separate install with its own license (LGPL/GPL depending on the build).

## Updating

### CLI

```sh
vertify update           # check and install the latest release
vertify update --check   # check only, no download
```

vertify downloads the release archive for your platform, checks it against `SHA256SUMS.txt`, and replaces the `vertify` and `vertify-gui` binaries next to the running executable. After a successful update, restart the terminal session or run `vertify --version` to confirm.

The updater looks for a newer semantic version than the one compiled into the binary. A release must publish `SHA256SUMS.txt`; archives without checksums are refused.

### GUI (Flip Stage)

The GUI checks for a new release in the background each time it starts. When a newer version is found, a narrow banner appears at the top of the window. Click it to download and install. Restart Vertify after the banner reports success.

### Manual

Download the latest archive from the [releases page](https://github.com/daylennguyen/vertify/releases), extract it, and replace your existing binaries. Keep ffmpeg and ffprobe in the same folder.

## Project layout

```
src/main.rs          CLI
src/bin/gui.rs       GUI entry
src/lib.rs           Public conversion types and re-exports
src/pipeline.rs      Probe, plan, ffmpeg command, convert()
src/update.rs        Self-update
src/gui/             Flip Stage (egui)
completions/         bash / zsh / fish
assets/fonts/        Syne + Source Sans 3 (OFL)
assets/screenshots/  README screenshots
```

The CLI and GUI call the same planning path. If you change encoding behavior, change it once in `src/pipeline.rs`.

## Requirements

| | |
|---|---|
| OS | Windows, macOS, Linux |
| Rust | 1.88+ (to build from source; see `rust-version` in `Cargo.toml`) |
| ffmpeg | Bundled in official releases. Source builds need ffmpeg 4.x+ with `libx264` on `PATH` (or `VERTIFY_FFMPEG_DIR`). |

Hardware acceleration is not used. That keeps the filter graph portable. For large files, prefer `--fast` or a lower `--size`.

## FAQ

**Do I need to install ffmpeg?**
Not if you use the Windows installer or an official release zip/tarball. ffmpeg ships in the same folder. Source/`cargo install` builds still need ffmpeg on `PATH`.

**Does it crop?**
No. The source is scaled with `force_original_aspect_ratio=decrease` and centered.

**Can I keep 16:9 and just add blur on the sides of a portrait clip?**
Yes — that is the default when the input is taller than it is wide. Or pass `--to 16:9`.

**Why is my file larger?**
You are re-encoding (and often *adding* pixels). Use a higher `--crf` (e.g. 23–26) for a smaller file, or lower `--size`. `--fast` speeds up encoding but usually makes the file **larger**, not smaller.

**Can I pass extra ffmpeg flags?**
Yes. Repeat `--ffmpeg-arg` for each extra token. Flags that start with `-` can be passed directly, for example: `--ffmpeg-arg -pix_fmt --ffmpeg-arg yuv420p`. The `--ffmpeg-arg=-pix_fmt` form also works. Extra arguments are appended after Vertify's own output options. You can still use `--dry-run` to inspect the final command.

**Square video?**
Pass `--to 9:16` or `--to 16:9`. Auto-detect refuses to guess.

**Why did a phone video flip the other way before?**
Vertify now reads rotation metadata, so a clip stored as landscape but displayed as portrait is treated as portrait.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please read the [Code of Conduct](CODE_OF_CONDUCT.md).

Bug reports and ideas: [open an issue](https://github.com/daylennguyen/vertify/issues/new/choose). Security: [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE) © Daylen Nguyen

Bundled GUI fonts (Syne, Source Sans 3) are SIL OFL 1.1 — see [assets/fonts](assets/fonts/README.md). Official releases bundle FFmpeg as a separate GPL program — see [THIRD_PARTY.md](THIRD_PARTY.md).
