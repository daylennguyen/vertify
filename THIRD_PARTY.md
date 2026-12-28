# Third-party software

Vertify itself is [MIT-licensed](LICENSE). Official releases also ship the following third-party components.

| Component | License | Location in a release |
|---|---|---|
| FFmpeg (`ffmpeg` and `ffprobe`) | Typically GPL | `third_party/ffmpeg/` |
| Syne and Source Sans 3 fonts | SIL OFL 1.1 | `third_party/fonts/` |

## FFmpeg

Official release archives **bundle FFmpeg** as a separate program that Vertify launches. FFmpeg is not linked into the Vertify binary.

Those bundled builds typically include x264 and are therefore **GPL**. Their license files ship in `third_party/ffmpeg/` inside the archive or install folder.

| Source | Link |
|---|---|
| FFmpeg project | <https://ffmpeg.org> |
| Windows and Linux builds | <https://github.com/BtbN/FFmpeg-Builds> |
| macOS Apple Silicon builds | <https://www.osxexperts.net/> |

## Fonts

The GUI fonts Syne and Source Sans 3 are licensed under SIL OFL 1.1. See [assets/fonts](assets/fonts/README.md). Official archives also include the OFL text under `third_party/fonts/`.

## README sample footage

The README screenshots use [Mountain lake (Unsplash)](https://commons.wikimedia.org/wiki/File:Mountain_lake_(Unsplash).jpg) from Wikimedia Commons, released under CC0.
