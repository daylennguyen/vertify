//! End-to-end conversion tests (require `ffmpeg` and `ffprobe` on PATH).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use vertify::{convert, probe, ConvertOptions, Fill, Target};

fn temp_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("vertify-{name}-{stamp}"));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn require_ffmpeg() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        && Command::new("ffprobe")
            .arg("-version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
}

fn synth_landscape_mp4(path: &Path) {
    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=1:size=320x180:rate=30",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
            "-shortest",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
        ])
        .arg(path)
        .status()
        .expect("ffmpeg");
    assert!(status.success(), "ffmpeg test clip generation failed");
}

#[test]
fn converts_landscape_to_vertical_9_16() {
    if !require_ffmpeg() {
        eprintln!("skipping: ffmpeg/ffprobe not on PATH");
        return;
    }
    vertify::ensure_tools().expect("vertify tool discovery");

    let dir = temp_dir("landscape-vertical");
    let input = dir.join("in.mp4");
    synth_landscape_mp4(&input);

    let output = dir.join("out.mp4");
    let opts = ConvertOptions {
        input,
        output: Some(output.clone()),
        to: Target::Vertical,
        fill: Fill::Color,
        size: 640,
        overwrite: true,
        ..ConvertOptions::default()
    };

    let written = convert(&opts).expect("convert");
    assert_eq!(written, output);
    assert!(output.is_file());

    let info = probe(&output).expect("probe output");
    assert_eq!(
        info.width * 16,
        info.height * 9,
        "expected 9:16 display aspect"
    );
    assert!(info.width >= 2 && info.height >= 2);
}

#[test]
fn dry_run_prints_ffmpeg_command_without_writing_output() {
    if !require_ffmpeg() {
        eprintln!("skipping: ffmpeg/ffprobe not on PATH");
        return;
    }

    let dir = temp_dir("dry-run");
    let input = dir.join("in.mp4");
    synth_landscape_mp4(&input);

    let output = dir.join("out.mp4");
    let opts = ConvertOptions {
        input,
        output: Some(output.clone()),
        to: Target::Vertical,
        dry_run: true,
        ..ConvertOptions::default()
    };

    convert(&opts).expect("dry run");
    assert!(!output.exists(), "dry run must not create the output file");
}
