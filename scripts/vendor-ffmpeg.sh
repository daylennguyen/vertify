#!/usr/bin/env sh
# Download a portable ffmpeg + ffprobe into $1 (destination directory).
set -eu

DEST="${1:?usage: vendor-ffmpeg.sh DEST_DIR}"
SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
# shellcheck disable=SC1091
. "$SCRIPT_DIR/ffmpeg-pins.env"

mkdir -p "$DEST"
WORK="$(mktemp -d)"
cleanup() { rm -rf "$WORK"; }
trap cleanup EXIT

OS="$(uname -s)"
ARCH="$(uname -m)"

verify_if_set() {
    file="$1"
    hash="$2"
    if [ -n "$hash" ]; then
        "$SCRIPT_DIR/verify-sha256.sh" "$file" "$hash"
    fi
}

btbn_base="https://github.com/BtbN/FFmpeg-Builds/releases/download/${BTBN_RELEASE}"

case "$OS-$ARCH" in
    Linux-x86_64|Linux-amd64)
        echo "Downloading pinned ffmpeg (${BTBN_RELEASE}, linux-x64)..."
        curl -fsSL --proto '=https' --tlsv1.2 -o "$WORK/ffmpeg.tar.xz" \
            "${btbn_base}/${LINUX_ASSET}"
        verify_if_set "$WORK/ffmpeg.tar.xz" "$LINUX_SHA256"
        tar -xJf "$WORK/ffmpeg.tar.xz" -C "$WORK"
        FFMPEG_BIN="$(find "$WORK" -type f -name ffmpeg | head -n 1)"
        FFPROBE_BIN="$(find "$WORK" -type f -name ffprobe | head -n 1)"
        ;;
    Darwin-arm64)
        echo "Downloading ffmpeg (macOS arm64)..."
        curl -fsSL --proto '=https' --tlsv1.2 -A "vertify-release" -o "$WORK/ffmpeg.zip" \
            "$MACOS_ARM64_FFMPEG_URL"
        curl -fsSL --proto '=https' --tlsv1.2 -A "vertify-release" -o "$WORK/ffprobe.zip" \
            "$MACOS_ARM64_FFPROBE_URL"
        verify_if_set "$WORK/ffmpeg.zip" "$MACOS_ARM64_FFMPEG_SHA256"
        verify_if_set "$WORK/ffprobe.zip" "$MACOS_ARM64_FFPROBE_SHA256"
        unzip -qo "$WORK/ffmpeg.zip" -d "$WORK"
        unzip -qo "$WORK/ffprobe.zip" -d "$WORK"
        FFMPEG_BIN="$(find "$WORK" -type f -name ffmpeg | head -n 1)"
        FFPROBE_BIN="$(find "$WORK" -type f -name ffprobe | head -n 1)"
        ;;
    Darwin-x86_64)
        echo "Downloading ffmpeg (macOS x64)..."
        curl -fsSL --proto '=https' --tlsv1.2 -o "$WORK/ffmpeg.zip" "$MACOS_X64_FFMPEG_URL"
        curl -fsSL --proto '=https' --tlsv1.2 -o "$WORK/ffprobe.zip" "$MACOS_X64_FFPROBE_URL"
        verify_if_set "$WORK/ffmpeg.zip" "$MACOS_X64_FFMPEG_SHA256"
        verify_if_set "$WORK/ffprobe.zip" "$MACOS_X64_FFPROBE_SHA256"
        unzip -qo "$WORK/ffmpeg.zip" -d "$WORK"
        unzip -qo "$WORK/ffprobe.zip" -d "$WORK"
        FFMPEG_BIN="$(find "$WORK" -type f -name ffmpeg | head -n 1)"
        FFPROBE_BIN="$(find "$WORK" -type f -name ffprobe | head -n 1)"
        ;;
    *)
        echo "error: no vendored ffmpeg source for $OS-$ARCH" >&2
        exit 1
        ;;
esac

if [ -z "${FFMPEG_BIN:-}" ] || [ -z "${FFPROBE_BIN:-}" ]; then
    echo "error: ffmpeg/ffprobe missing from the downloaded archive" >&2
    exit 1
fi

cp "$FFMPEG_BIN" "$DEST/ffmpeg"
cp "$FFPROBE_BIN" "$DEST/ffprobe"
chmod +x "$DEST/ffmpeg" "$DEST/ffprobe"

THIRD="$DEST/third_party/ffmpeg"
mkdir -p "$THIRD"

if [ "$OS" = "Linux" ]; then
    cat >"$THIRD/SOURCE.txt" <<EOF
FFmpeg (linux-x64 static GPL build)
Release: ${BTBN_RELEASE}
Asset: ${LINUX_ASSET}
https://github.com/BtbN/FFmpeg-Builds/releases/tag/${BTBN_RELEASE}
https://ffmpeg.org
License: GPL (x264). Vertify invokes ffmpeg as a separate program.
EOF
    find "$WORK" -type f \( -name 'COPYING*' -o -name 'LICENSE*' \) | head -n 8 |
        while read -r f; do
            cp "$f" "$THIRD/$(basename "$f")"
        done
elif [ "$OS" = "Darwin" ]; then
    cat >"$THIRD/SOURCE.txt" <<EOF
FFmpeg (macOS ${ARCH})
https://ffmpeg.org
License: depends on the upstream build (often GPL/LGPL). Vertify invokes ffmpeg as a separate program.
EOF
fi

echo "Vendored ffmpeg into $DEST"
