# Contributing to vertify

Thanks for wanting to improve vertify. Small, focused changes are easier to review than large ones.

## Development setup

You need:

- [Rust](https://rustup.rs) 1.88 or newer (stable; matches `rust-version` in `Cargo.toml`)
- [ffmpeg](https://ffmpeg.org) and `ffprobe` on your `PATH` when running conversions or the ffmpeg integration tests (official releases bundle ffmpeg)

```sh
git clone https://github.com/daylennguyen/vertify.git
cd vertify
cargo test --lib
cargo test --test conversion_integration
cargo test --test ffmpeg_integration
cargo run -- --help
cargo run --bin vertify-gui
```

CLI-only build (no GUI dependencies):

```sh
cargo build --locked --bin vertify --no-default-features
```

## What to work on

- Bugs and UX papercuts in the CLI or Flip Stage GUI
- Better defaults, clearer errors, and docs
- Tests for planning / filter construction, plus Linux CI `ffmpeg_integration` tests when changing the encode path
- Completions, installers, and packaging

Open an issue before starting a large feature so we can agree on the shape.

## Code style

- `cargo fmt --all`
- `cargo clippy --all-targets`
- Match existing naming and error-handling (`anyhow`, explicit `bail!`)
- Keep the conversion pipeline in `src/pipeline.rs` so the CLI and GUI share one implementation

## GUI visual tests

```sh
cargo test --test gui_visual -- --test-threads=1
```

Use a single test thread — wgpu snapshot rendering is not safe to parallelize. After an intentional UI change:

```sh
# Unix
UPDATE_SNAPSHOTS=true cargo test --test gui_visual -- --test-threads=1

# PowerShell
$env:UPDATE_SNAPSHOTS="true"; cargo test --test gui_visual -- --test-threads=1
```

Commit updated baselines in `tests/snapshots/` with the UI change. Do not commit `*.diff.png` or `*.new.png`. README screenshots live in `assets/screenshots/` and should be recaptured from the running app when the visible UI changes.

## Shell completions

After changing CLI flags:

```sh
cargo build --release --bin vertify
# Unix Makefile:
make completions

# Or by hand:
./target/release/vertify --completions bash > completions/vertify.bash
./target/release/vertify --completions zsh  > completions/_vertify
./target/release/vertify --completions fish > completions/vertify.fish
```

CI runs `make check-completions` on Linux; the PR will fail if `completions/` is stale.

## Releases

Releases are published from a `vMAJOR.MINOR.PATCH` tag that matches `version` in `Cargo.toml`. The release workflow waits for CI, then builds Windows, Linux x64, and macOS Apple Silicon archives with ffmpeg bundled.

## Pull requests

- One concern per PR
- Include tests when behavior changes
- Update `CHANGELOG.md` under an `Unreleased` section for user-facing changes
- Fill in the PR template

By contributing you agree that your work is licensed under the MIT License in this repository.
