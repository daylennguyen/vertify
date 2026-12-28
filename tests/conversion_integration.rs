use std::path::PathBuf;
use std::process::Command;
use vertify::{convert, prepare_encode, AudioMode, ConvertOptions, Target};

fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn tmp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vertify-it-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn make_test_clip(path: &std::path::Path, w: u32, h: u32, seconds: &str) {
    let status = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            &format!("testsrc=size={w}x{h}:rate=30"),
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
            "-t",
            seconds,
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
    assert!(status.success());
}

#[test]
fn integration_landscape_to_vertical() {
    if !ffmpeg_available() {
        eprintln!("skipping: ffmpeg not available");
        return;
    }
    let dir = tmp_dir();
    let input = dir.join("landscape.mp4");
    let output = dir.join("landscape_vertical.mp4");
    make_test_clip(&input, 320, 180, "1");
    let opts = ConvertOptions {
        input,
        output: Some(output.clone()),
        to: Target::Vertical,
        size: 320,
        overwrite: true,
        ..Default::default()
    };
    assert_eq!(convert(&opts).unwrap(), output);
}

#[test]
fn integration_same_path_blocked() {
    if !ffmpeg_available() {
        return;
    }
    let dir = tmp_dir();
    let input = dir.join("same.mp4");
    make_test_clip(&input, 160, 90, "0.5");
    let opts = ConvertOptions {
        input: input.clone(),
        output: Some(input.clone()),
        to: Target::Vertical,
        size: 160,
        overwrite: true,
        ..Default::default()
    };
    assert!(convert(&opts).is_err());
}

#[test]
fn integration_pcm_uses_aac() {
    if !ffmpeg_available() {
        return;
    }
    let dir = tmp_dir();
    let input = dir.join("pcm.mp4");
    let output = dir.join("pcm_vertical.mp4");
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=160x90:rate=30",
            "-f",
            "lavfi",
            "-i",
            "sine=duration=1",
            "-t",
            "0.5",
            "-c:v",
            "libx264",
            "-c:a",
            "pcm_s16le",
        ])
        .arg(&input)
        .status()
        .unwrap();
    let opts = ConvertOptions {
        input,
        output: Some(output.clone()),
        to: Target::Vertical,
        size: 160,
        overwrite: true,
        audio_mode: AudioMode::Copy,
        ..Default::default()
    };
    assert_eq!(prepare_encode(&opts).unwrap().audio_mode, AudioMode::Aac);
    convert(&opts).unwrap();
}
