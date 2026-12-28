# Contributing to vertify

Thanks for wanting to improve vertify. Small, focused changes are easier to review than large ones.

## Development setup

You need:

- [Rust](https://rustup.rs) 1.88 or newer (stable; matches `rust-version` in `Cargo.toml`)
- [ffmpeg](https://ffmpeg.org) and `ffprobe` on your `PATH` to run conversions or the ffmpeg integration tests (official releases bundle ffmpeg)

```sh
git clone https://github.com/daylennguyen/vertify.git
cd vertify

# Run the tests
cargo test --lib
cargo test --test conversion_integration
cargo test --test ffmpeg_integration

# Try the CLI and GUI
cargo run -- --help
cargo run --bin vertify-gui
```

To build only the CLI, without GUI dependencies:

```sh
cargo build --locked --bin vertify --no-default-features
```

## Project layout

| Path | Purpose |
|---|---|
| `src/main.rs` | CLI |
| `src/bin/gui.rs` | GUI entry point |
| `src/lib.rs` | Public conversion types and re-exports |
| `src/pipeline.rs` | Probe, plan, ffmpeg command, and `convert()` |
| `src/update.rs` | Self-update |
| `src/gui/` | Flip Stage (egui) |
| `tests/` | Integration and GUI visual tests |
| `completions/` | bash, zsh, and fish completions |
| `installer/windows/` | Windows installer ([notes](installer/windows/README.md)) |
| `scripts/` | ffmpeg vendoring and checksum helpers |
| `assets/fonts/` | Syne and Source Sans 3 (OFL) |
| `assets/screenshots/` | README screenshots |

The CLI and GUI call the same planning path. Change encoding behavior once in `src/pipeline.rs`.

## What to work on

- Bugs and UX papercuts in the CLI or Flip Stage GUI
- Better defaults, clearer errors, and docs
- Tests for planning and filter construction, plus Linux CI `ffmpeg_integration` tests when changing the encode path
- Completions, installers, and packaging

Open an issue before starting a large feature so we can agree on the shape.

## Code style

```sh
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
```

- Match existing naming and error handling (`anyhow`, explicit `bail!`).
- Keep the conversion pipeline in `src/pipeline.rs` so the CLI and GUI share one implementation.

## GUI visual tests

```sh
cargo test --test gui_visual -- --test-threads=1
```

> [!IMPORTANT]
> Use a single test thread. wgpu snapshot rendering is not safe to parallelize.

After an intentional UI change, update the baselines:

```sh
# Unix
UPDATE_SNAPSHOTS=true cargo test --test gui_visual -- --test-threads=1
```

```powershell
# PowerShell
$env:UPDATE_SNAPSHOTS="true"; cargo test --test gui_visual -- --test-threads=1
```

- Commit updated baselines in `tests/snapshots/` with the UI change.
- Do not commit `*.diff.png` or `*.new.png`.
- README screenshots in `assets/screenshots/` are separate from the test baselines. Recapture them from the app when the visible UI changes.

## Shell completions

Regenerate the checked-in completions after changing CLI flags:

```sh
make completions
```

Or generate them by hand:

```sh
cargo build --release --bin vertify
./target/release/vertify --completions bash > completions/vertify.bash
./target/release/vertify --completions zsh  > completions/_vertify
./target/release/vertify --completions fish > completions/vertify.fish
```

CI runs `make check-completions` on Linux, and the PR fails if `completions/` is stale.

## Pull requests

- Keep each PR to one concern.
- Include tests when behavior changes.
- Update `CHANGELOG.md` under the `Unreleased` section for user-facing changes.
- Fill in the PR template.

By contributing, you agree that your work is licensed under the [MIT License](LICENSE) in this repository.

## Releases

1. Set `version` in `Cargo.toml`.
2. Push a matching `vMAJOR.MINOR.PATCH` tag.
3. The release workflow waits for CI to pass, then publishes a [GitHub Release](https://github.com/daylennguyen/vertify/releases/latest).

Each release includes a Windows installer, a portable Windows zip, and Linux x64 and macOS Apple Silicon archives, all with ffmpeg bundled, plus `SHA256SUMS.txt`.
