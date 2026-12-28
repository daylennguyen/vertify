<p align="center">
  <img src="assets/logo.svg" alt="vertify logo" width="112" height="112">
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
  <a href="#gui-flip-stage">GUI</a> ·
  <a href="#cli">CLI</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#updating">Updating</a> ·
  <a href="#faq">FAQ</a>
</p>

<p align="center">
  <img src="assets/screenshots/ready_blur.png" alt="Flip Stage previewing a landscape alpine lake clip letterboxed into 9:16 with blurred top and bottom bars" width="820">
</p>

Social platforms want **9:16**, but your camera, screen recording, or talk is **16:9**. Cropping throws away half the picture. vertify letterboxes instead: it scales the original frame to fit and fills the empty space with a blurred copy of the same clip (the look used by Reels, Shorts, and TikTok) or a solid color.

- **Landscape in** → 9:16 out
- **Portrait in** → 16:9 out
- **Force a direction** with `--to 9:16` or `--to 16:9`

## Why vertify

| Feature | Crop to 9:16 | Manual ffmpeg | **vertify** |
|---|---|---|---|
| Keeps the whole frame | No | If you write the filter | **Yes** |
| Blurred background bars | DIY | Long `filter_complex` | `--fill blur` |
| Solid color bars | DIY | `pad=` + color | `--fill color --color white` |
| Auto landscape ↔ portrait | No | Probe first | Default |
| Dry-run the exact command | No | You *are* the command | `--dry-run` |
| Desktop preview | No | No | `vertify-gui` |

## Install

Download a build from the [latest release](https://github.com/daylennguyen/vertify/releases/latest). Every official release bundles `ffmpeg` and `ffprobe`, so there is nothing else to install.

| Platform | Download |
|---|---|
| Windows x64 | `VertifySetup-*-windows-x64.exe` (installer) or `vertify-*-windows-x64.zip` (portable) |
| macOS Apple Silicon | `vertify-*-macos-arm64.tar.gz` |
| Linux x64 | `vertify-*-linux-x64.tar.gz` |

Archive names follow `vertify-v<version>-<short-sha>-<platform>`. Each release also includes `SHA256SUMS.txt`.

### Windows

1. Download **`VertifySetup-*-windows-x64.exe`**.
2. Run the installer. It installs Vertify and ffmpeg in `%LOCALAPPDATA%\Programs\Vertify` without an admin prompt.
3. Launch **Vertify** from the Start menu, or run `vertify` in a terminal if you left the PATH option checked.

**Portable option:** unzip `vertify-*-windows-x64.zip` and double-click `vertify-gui.exe`. Keep `vertify.exe`, `vertify-gui.exe`, `ffmpeg.exe`, and `ffprobe.exe` in the same folder.

### macOS and Linux

Download the archive for your platform, unpack it, and run `./vertify-gui` or `./vertify`.

```sh
tar -xzf vertify-v0.1.1-<short-sha>-macos-arm64.tar.gz
cd vertify-v0.1.1-<short-sha>-macos-arm64
./vertify-gui
```

On Linux, use the `linux-x64` tarball the same way. Move the whole folder somewhere stable, such as `~/Applications/vertify`, so the binaries stay next to ffmpeg.

### From source

<details>
<summary>Build with Rust and Cargo</summary>

Source builds do **not** vendor ffmpeg. Install it yourself first:

```sh
# macOS
brew install ffmpeg

# Ubuntu / Debian
sudo apt install ffmpeg

# Windows (winget)
winget install Gyan.FFmpeg
```

Then install vertify:

```sh
cargo install --git https://github.com/daylennguyen/vertify --locked
```

Or build from a clone:

```sh
git clone https://github.com/daylennguyen/vertify.git
cd vertify
./install.sh          # Unix
.\install.ps1         # Windows
```

Other options:

```sh
# Unix prefix install (default ~/.local/bin); expects ffmpeg on PATH
make install

# CLI-only build without GUI dependencies
cargo build --release --locked --bin vertify --no-default-features

# Use ffmpeg and ffprobe from a specific folder
VERTIFY_FFMPEG_DIR=/path/to/ffmpeg-bin vertify talk.mp4
```

</details>

### Shell completions

<details>
<summary>bash, zsh, fish, and PowerShell</summary>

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

</details>

## Quick start

```sh
# Auto: 16:9 in → 9:16 out (talk_vertical.mp4)
#       9:16 in → 16:9 out (talk_horizontal.mp4)
vertify talk.mp4
```

<p align="center">
  <img src="assets/screenshots/cli-convert.png" alt="Terminal session converting talk.mp4 to talk_vertical.mp4" width="820">
  <br>
  <em><code>vertify talk.mp4</code> writes <code>talk_vertical.mp4</code> next to the source.</em>
</p>

More examples:

```sh
# Force vertical with social-style blur
vertify talk.mp4 --to 9:16 --fill blur

# White bars, 4K-class long edge, fastest encode (larger file)
vertify talk.mp4 --fill color --color white --size 3840 --fast

# Print the plan as JSON without encoding
vertify talk.mp4 --to 9:16 --json-plan

# Print the ffmpeg command without running it
vertify talk.mp4 --dry-run
```

## GUI (Flip Stage)

Flip Stage is a small desktop app for previewing the letterbox before you export.

```sh
vertify-gui
# or, from a source checkout
cargo run --release --bin vertify-gui
```

<p align="center">
  <img src="assets/screenshots/idle_stage.png" alt="Flip Stage idle screen inviting you to drop a video onto the phone frame" width="760">
  <br>
  <em>Drop a clip onto the stage to get started.</em>
</p>

1. **Open a clip.** Drop a video onto the phone frame, click **Open…**, or press <kbd>O</kbd>.
2. **Preview.** The stage shows the letterboxed result with blur or solid fill.
3. **Adjust.** Open **Settings** to change the target, size, fill, and quality.
4. **Export.** Click **Export** or the frame, or press <kbd>Enter</kbd> or <kbd>Space</kbd>.
5. **Find the file.** Use **Reveal** to open it, **Open folder** to open its directory, or **Flip another** to clear the stage.

**Copy cmd** copies the ffmpeg command for the current settings. During an encode, the stage shows progress, and **Cancel** or <kbd>Esc</kbd> stops ffmpeg. Hover any control for a tooltip, or hover the status line under the brand for more detail.

### Settings

<p align="center">
  <img src="assets/screenshots/backstage_open.png" alt="Flip Stage Settings panel with target, size, blur, and quality controls" width="760">
  <br>
  <em>Settings apply on the next export.</em>
</p>

The scrollable **Settings** panel controls:

- Target aspect, with a **Swap** button
- Long edge, from presets or a custom value
- Blur strength or bar color
- CRF quality, fast encode, and overwrite
- **Reset** to restore the defaults

### After export

<p align="center">
  <img src="assets/screenshots/done_overlay.png" alt="Flip Stage after export, with Reveal, Open folder, and Flip another buttons beside the exported vertical frame" width="760">
  <br>
  <em>Reveal the finished video or start the next one.</em>
</p>

### Keyboard shortcuts

| Key | Action |
|---|---|
| <kbd>O</kbd> | Open a video |
| <kbd>Enter</kbd> / <kbd>Space</kbd> | Export |
| <kbd>,</kbd> | Toggle Settings |
| <kbd>?</kbd> | Toggle the shortcuts panel |
| <kbd>Esc</kbd> | Close a panel or cancel an encode |

## CLI

```text
vertify [OPTIONS] <INPUT> [OUTPUT]
vertify update [--check]
```

If `OUTPUT` is omitted, vertify writes `<stem>_vertical.mp4` or `<stem>_horizontal.mp4` next to the input. Output files must use the `.mp4` extension, and vertify refuses to write over the input file.

### Frame

| Flag | Default | Description |
|------|---------|-------------|
| `-t, --to <auto\|9:16\|16:9>` | `auto` | Target aspect. `auto` flips orientation. Aliases: `vertical`, `horizontal` |
| `-f, --fill <blur\|color>` | `blur` | Empty-space fill |
| `--size <px>` | `1920` | Long edge of the output canvas (1920 = 1080p-class). Range: 2–8192 |
| `--color <name/hex>` | `black` | Bar color for `--fill color`: `black`, `white`, `red`, `green`, `blue`, `gray`/`grey`, or `#RRGGBB` |
| `--blur <n>` | `40` | Blur strength for `--fill blur`. Range: 1–1024; clamped to the canvas |

### Encoding

| Flag | Default | Description |
|------|---------|-------------|
| `--crf <n>` | `21` | x264 quality (lower = better; 18–28 is the usual range). Range: 0–51 |
| `--fast` | off | `ultrafast` preset (larger file) |
| `--preset <preset>` | `veryfast` | x264 preset (`ultrafast`…`placebo`). Overrides `--fast` |
| `--start <time>` | — | Seek into the source before encoding |
| `--duration <time>` | — | Encode only the specified duration |
| `--no-faststart` | off | Disable `+faststart` |
| `--ffmpeg-arg <arg>` | — | Pass an extra ffmpeg argument (repeatable). Hyphen values work: `--ffmpeg-arg -pix_fmt --ffmpeg-arg yuv420p` |

### Audio and metadata

| Flag | Default | Description |
|------|---------|-------------|
| `--audio-mode <copy\|aac\|none>` | `copy` | Copy AAC audio, force AAC, or drop audio. Non-AAC sources are encoded to AAC in `copy` mode |
| `--audio-bitrate <rate>` | `192k` | AAC bitrate when audio is encoded |
| `--map-metadata` | off | Copy source metadata into the output |

### Output

| Flag | Default | Description |
|------|---------|-------------|
| `--output-dir <dir>` | — | Directory for autogenerated output files (ignored when `OUTPUT` is set) |
| `--suffix <text>` | — | Extra suffix for the autogenerated output name (no path separators) |
| `-y, --overwrite` | off | Replace an existing output file |
| `--open` | off | Open the output file after a successful encode |

### Inspection and utilities

| Flag or command | Default | Description |
|------|---------|-------------|
| `--dry-run` | off | Print the ffmpeg command without encoding |
| `--json-plan` | off | Print the resolved conversion plan as JSON and exit |
| `--loglevel <quiet\|error\|warning\|info>` | `warning` | ffmpeg log verbosity |
| `--completions <shell>` | — | Write completions to stdout (`bash`, `zsh`, `fish`, `powershell`, `elvish`) |
| `update [--check]` | — | Check for and install a newer release. `--check` only reports availability |

### Behavior notes

- Square input requires an explicit `--to 9:16` or `--to 16:9`.
- Phone clips with rotation metadata are oriented from their display size.
- If the input already matches the target aspect, vertify warns and re-encodes.
- `--audio-mode copy` stream-copies AAC. Other codecs are encoded to AAC at `--audio-bitrate` so the MP4 stays widely playable.
- Output is H.264 (`libx264`) in MP4 with `+faststart` for web playback.
- Canvas dimensions are forced even so x264 can encode them.
- The CLI writes through a temporary file and renames it on success, so a failed or cancelled encode does not replace a previous output.

Run `vertify --help` for the full flag list or `vertify --version` to check your version.

## How it works

<p align="center">
  <img src="assets/demo-flip.svg" alt="Landscape 16:9 letterboxed into 9:16 with blur bars, never cropped" width="640">
</p>

1. **Probe** the input with `ffprobe`: display width and height after rotation and pixel aspect ratio, duration, chosen video stream, and audio codec.
2. **Resolve** the target: landscape → 9:16 and portrait → 16:9, unless `--to` is set.
3. **Size** a 9:16 or 16:9 canvas whose long edge is `--size`, using even pixel dimensions.
4. **Filter** the frame:
   - **Blur:** split the video, scale and crop a downscaled copy to fill the canvas, apply `boxblur`, scale it back up, then scale the original to *fit* and overlay it centered.
   - **Color:** scale to fit and `pad` with the chosen color.
5. **Encode** with `libx264` (`veryfast`, or `ultrafast` with `--fast`). Copy AAC audio or encode other codecs to AAC, and add `-movflags +faststart`.

`--dry-run` prints the resulting ffmpeg command so you can paste, tweak, or learn from it.

vertify is an MIT-licensed Rust frontend and does not link against ffmpeg. ffmpeg is a separate program with its own license (LGPL or GPL depending on the build).

## Updating

### From the CLI

```sh
vertify update           # check and install the latest release
vertify update --check   # check only, no download
```

vertify looks for a newer semantic version than the one compiled into the binary and asks before downloading. It downloads the release archive for your platform, verifies it against `SHA256SUMS.txt`, and replaces the `vertify` and `vertify-gui` binaries next to the running executable. Releases without `SHA256SUMS.txt` are refused. After updating, restart the terminal session or run `vertify --version` to confirm.

### From the GUI

The GUI checks for a new release in the background each time it starts. When a newer version is found, a narrow banner appears at the top of the window. Click it to download and install, then restart Vertify after the banner reports success.

### Manually

Download the latest archive from the [releases page](https://github.com/daylennguyen/vertify/releases), extract it, and replace your existing binaries. Keep ffmpeg and ffprobe in the same folder.

## Requirements

| Requirement | Details |
|---|---|
| OS | Windows, macOS, Linux |
| Rust | 1.88+ to build from source (see `rust-version` in `Cargo.toml`) |
| ffmpeg | Bundled in official releases. Source builds need ffmpeg 4.x+ with `libx264` on `PATH` or in `VERTIFY_FFMPEG_DIR`. |

Hardware acceleration is not used, which keeps the filter graph portable. For large files, prefer `--fast` or a lower `--size`.

## FAQ

<details>
<summary><strong>Do I need to install ffmpeg?</strong></summary>

Not if you use the Windows installer or an official release archive. ffmpeg ships in the same folder. Source and `cargo install` builds still need ffmpeg on `PATH`.

</details>

<details>
<summary><strong>Does it crop?</strong></summary>

No. The source is scaled with `force_original_aspect_ratio=decrease` and centered.

</details>

<details>
<summary><strong>Can I turn a portrait clip into 16:9 with blur on the sides?</strong></summary>

Yes. That is the default when the input is taller than it is wide. You can also pass `--to 16:9`.

</details>

<details>
<summary><strong>Why is my file larger?</strong></summary>

You are re-encoding and often *adding* pixels. Use a higher `--crf` (for example 23–26) or a lower `--size` for a smaller file. `--fast` speeds up encoding but usually makes the file **larger**.

</details>

<details>
<summary><strong>Can I pass extra ffmpeg flags?</strong></summary>

Yes. Repeat `--ffmpeg-arg` for each extra token. Flags that start with `-` can be passed directly, such as `--ffmpeg-arg -pix_fmt --ffmpeg-arg yuv420p`. The `--ffmpeg-arg=-pix_fmt` form also works. Extra arguments are appended after vertify's own output options. Use `--dry-run` to inspect the final command.

</details>

<details>
<summary><strong>What about square video?</strong></summary>

Pass `--to 9:16` or `--to 16:9`. Auto-detect refuses to guess.

</details>

<details>
<summary><strong>Why did a phone video flip the other way before?</strong></summary>

vertify now reads rotation metadata, so a clip stored as landscape but displayed as portrait is treated as portrait.

</details>

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, project layout, visual tests, and the release process. Please read the [Code of Conduct](CODE_OF_CONDUCT.md).

- Bug reports and ideas: [open an issue](https://github.com/daylennguyen/vertify/issues/new/choose)
- Security reports: [SECURITY.md](SECURITY.md)
- Release history: [CHANGELOG.md](CHANGELOG.md)

## License

[MIT](LICENSE) © Daylen Nguyen

Bundled GUI fonts (Syne and Source Sans 3) are licensed under SIL OFL 1.1; see [assets/fonts](assets/fonts/README.md). Official releases bundle FFmpeg as a separate GPL program; see [THIRD_PARTY.md](THIRD_PARTY.md).
