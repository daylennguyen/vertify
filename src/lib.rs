use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod pipeline;

#[cfg(feature = "gui")]
pub mod gui;
pub mod update;

pub use pipeline::{
    build_plan, convert, effective_audio_mode, encode_command, ensure_tools, fill_color_ffmpeg,
    is_valid_fill_color, parse_fill_color, prepare_encode, probe, render, render_command,
    render_json_plan, run_encode, shell_quote, validate_options, EncodeJob,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Auto,
    Vertical,
    Horizontal,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Fill {
    Blur,
    Color,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AudioMode {
    Copy,
    Aac,
    None,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Quiet,
    Error,
    Warning,
    Info,
}

impl LogLevel {
    pub(crate) fn as_ffmpeg(self) -> &'static str {
        match self {
            Self::Quiet => "quiet",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ConvertOptions {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub output_dir: Option<PathBuf>,
    pub suffix: Option<String>,
    pub to: Target,
    pub fill: Fill,
    pub size: u32,
    pub color: String,
    pub blur: u32,
    pub fast: bool,
    pub preset: Option<String>,
    pub crf: u32,
    pub overwrite: bool,
    pub dry_run: bool,
    pub ffmpeg_args: Vec<String>,
    pub audio_mode: AudioMode,
    pub audio_bitrate: String,
    pub map_metadata: bool,
    pub start: Option<String>,
    pub duration: Option<String>,
    pub loglevel: LogLevel,
    pub no_faststart: bool,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            output: None,
            output_dir: None,
            suffix: None,
            to: Target::Auto,
            fill: Fill::Blur,
            size: 1920,
            color: "black".into(),
            blur: 40,
            fast: false,
            preset: None,
            crf: 21,
            overwrite: false,
            dry_run: false,
            ffmpeg_args: Vec::new(),
            audio_mode: AudioMode::Copy,
            audio_bitrate: "192k".into(),
            map_metadata: false,
            start: None,
            duration: None,
            loglevel: LogLevel::Warning,
            no_faststart: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProbeInfo {
    pub width: u32,
    pub height: u32,
    pub duration_secs: f64,
    pub video_ordinal: u32,
    pub needs_setsar: bool,
    pub is_hdr: bool,
    pub audio_codec: Option<String>,
}

impl ProbeInfo {
    pub fn orientation(&self) -> Orientation {
        match self.width.cmp(&self.height) {
            std::cmp::Ordering::Greater => Orientation::Landscape,
            std::cmp::Ordering::Less => Orientation::Portrait,
            std::cmp::Ordering::Equal => Orientation::Square,
        }
    }

    pub fn is_square(&self) -> bool {
        self.width == self.height
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Orientation {
    Landscape,
    Portrait,
    Square,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub target: Target,
    pub out_w: u32,
    pub out_h: u32,
    pub output: PathBuf,
    pub already_oriented: bool,
    pub filter: String,
    pub video_ordinal: u32,
    pub needs_setsar: bool,
    pub is_hdr: bool,
}

pub fn resolve_target(to: Target, probe: &ProbeInfo) -> Result<Target> {
    match to {
        Target::Auto => {
            if probe.width > probe.height {
                Ok(Target::Vertical)
            } else if probe.height > probe.width {
                Ok(Target::Horizontal)
            } else {
                bail!(
                    "input is square ({}x{}); choose 9:16 or 16:9 explicitly",
                    probe.width,
                    probe.height
                );
            }
        }
        t => Ok(t),
    }
}

pub fn default_output(
    input: &Path,
    target: Target,
    output_dir: Option<&Path>,
    suffix: Option<&str>,
) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let orientation_suffix = match target {
        Target::Vertical => "vertical",
        _ => "horizontal",
    };
    let extra = suffix.filter(|s| !s.trim().is_empty());
    let file_name = match extra {
        Some(extra) => format!("{stem}_{orientation_suffix}_{extra}.mp4"),
        None => format!("{stem}_{orientation_suffix}.mp4"),
    };
    output_dir
        .map(|dir| dir.join(&file_name))
        .unwrap_or_else(|| input.with_file_name(file_name))
}

pub fn canvas_size(size: u32, target: Target) -> (u32, u32) {
    let long = size & !1;
    let short = ((long * 9 + 8) / 16) & !1;
    match target {
        Target::Vertical => (short, long),
        Target::Horizontal => (long, short),
        Target::Auto => unreachable!("resolve target before canvas_size"),
    }
}

/// Extract a single preview frame (PNG bytes) for the Flip Stage.
pub fn extract_preview_png(input: &Path, at_secs: f64) -> Result<Vec<u8>> {
    use anyhow::Context;
    let ffmpeg = pipeline::ffmpeg_bin_for_preview()?;
    let out = Command::new(&ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{at_secs:.3}"),
            "-i",
        ])
        .arg(input)
        .args(["-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .context("failed to launch ffmpeg for preview")?;
    if !out.status.success() || out.stdout.is_empty() {
        let out = Command::new(&ffmpeg)
            .args(["-hide_banner", "-loglevel", "error", "-i"])
            .arg(input)
            .args(["-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .context("failed to launch ffmpeg for preview")?;
        if !out.status.success() || out.stdout.is_empty() {
            bail!("could not extract a preview frame");
        }
        return Ok(out.stdout);
    }
    Ok(out.stdout)
}

pub fn exe_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

pub fn tool_candidates(name: &str) -> Vec<PathBuf> {
    let filename = exe_name(name);
    let mut out = Vec::new();
    if let Ok(dir) = std::env::var("VERTIFY_FFMPEG_DIR") {
        out.push(PathBuf::from(dir).join(&filename));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join(&filename));
            out.push(dir.join("ffmpeg").join(&filename));
            out.push(dir.join("bin").join(&filename));
        }
    }
    out.push(PathBuf::from(filename));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pipeline::parse_probe_json;

    fn sample_probe(w: u32, h: u32) -> ProbeInfo {
        ProbeInfo {
            width: w,
            height: h,
            duration_secs: 10.0,
            video_ordinal: 0,
            needs_setsar: false,
            is_hdr: false,
            audio_codec: None,
        }
    }

    #[test]
    fn canvas_size_vertical_1080p_class() {
        assert_eq!(canvas_size(1920, Target::Vertical), (1080, 1920));
    }

    #[test]
    fn blur_filter_uses_downscaled_background() {
        let f =
            pipeline::build_video_filter_for_test(Fill::Blur, 1080, 1920, 40, 0, false).unwrap();
        assert!(f.contains("scale=270:480"));
    }

    #[test]
    fn parse_probe_rotation_json() {
        let sample = br#"{
            "format": {"duration": "3.0"},
            "streams": [{
                    "codec_type": "video",
                    "width": 640,
                    "height": 360,
                    "sample_aspect_ratio": "1:1",
                    "disposition": {"attached_pic": 0},
                    "side_data_list": [{"rotation": -90}]
            }]
        }"#;
        let info = parse_probe_json(sample).unwrap();
        assert_eq!(info.width, 360);
        assert_eq!(info.height, 640);
    }

    #[test]
    fn validation_rejects_trim_beyond_duration() {
        let opts = ConvertOptions {
            input: PathBuf::from("in.mp4"),
            start: Some("10".into()),
            to: Target::Vertical,
            ..Default::default()
        };
        assert!(build_plan(&opts, &sample_probe(1280, 720)).is_err());
    }

    #[test]
    fn json_plan_is_valid_json() {
        let plan = Plan {
            target: Target::Vertical,
            out_w: 1080,
            out_h: 1920,
            output: PathBuf::from("out\"test.mp4"),
            already_oriented: false,
            filter: String::new(),
            video_ordinal: 0,
            needs_setsar: false,
            is_hdr: false,
        };
        let json = render_json_plan(&plan, Fill::Blur);
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["output_path"], "out\"test.mp4");
    }

    #[test]
    fn effective_audio_encodes_non_aac_by_default() {
        let mut p = sample_probe(1280, 720);
        p.audio_codec = Some("opus".into());
        assert_eq!(effective_audio_mode(AudioMode::Copy, &p), AudioMode::Aac);
    }
}
