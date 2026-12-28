//! Conversion planning and ffmpeg execution.

use crate::{AudioMode, ConvertOptions, Fill, Plan, ProbeInfo, Target};
use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::OnceLock;

const MIN_SIZE: u32 = 2;
const MAX_SIZE: u32 = 8192;
const MAX_CRF: u32 = 51;
const MAX_BLUR: u32 = 1024;

#[derive(Clone, Debug)]
pub struct EncodeJob {
    pub plan: Plan,
    pub audio_mode: AudioMode,
    pub preset: String,
    pub encode_output: PathBuf,
}

fn parse_time_secs(raw: Option<&str>) -> Result<Option<f64>> {
    let Some(s) = raw else {
        return Ok(None);
    };
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    if let Ok(v) = s.parse::<f64>() {
        return Ok(Some(v));
    }
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 3 {
        let h: f64 = parts[0].parse().context("invalid start/duration hours")?;
        let m: f64 = parts[1].parse().context("invalid start/duration minutes")?;
        let sec: f64 = parts[2].parse().context("invalid start/duration seconds")?;
        return Ok(Some(h * 3600.0 + m * 60.0 + sec));
    }
    bail!("could not parse time value: {s}");
}

fn probe_impl(path: &Path) -> Result<ProbeInfo> {
    let out = Command::new(ffprobe_bin()?)
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-show_entries",
            "stream=index,codec_type,codec_name,width,height,sample_aspect_ratio,color_transfer,color_primaries:stream_disposition=attached_pic",
            "-show_entries",
            "stream_side_data=rotation",
            "-of",
            "json",
        ])
        .arg(path)
        .output()
        .context("failed to launch ffprobe")?;
    if !out.status.success() {
        bail!("ffprobe could not read {}", path.display());
    }
    parse_probe_json(&out.stdout)
}

pub fn parse_probe_json(bytes: &[u8]) -> Result<ProbeInfo> {
    let v: serde_json::Value =
        serde_json::from_slice(bytes).context("could not parse ffprobe JSON")?;
    let duration_secs = v
        .pointer("/format/duration")
        .and_then(|d| d.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let streams = v
        .get("streams")
        .and_then(|s| s.as_array())
        .context("ffprobe returned no streams")?;

    let mut video_ord = 0u32;
    let mut picked = None;
    let mut ordinal_for_pick = 0u32;
    for stream in streams {
        if stream.get("codec_type").and_then(|t| t.as_str()) != Some("video") {
            continue;
        }
        let attached = stream
            .pointer("/disposition/attached_pic")
            .and_then(|a| a.as_i64())
            .unwrap_or(0);
        if attached == 1 {
            video_ord += 1;
            continue;
        }
        if picked.is_none() {
            picked = Some(stream);
            ordinal_for_pick = video_ord;
        }
        video_ord += 1;
    }
    let stream = picked.ok_or_else(|| anyhow::anyhow!("no video stream found"))?;

    let stored_w = stream
        .get("width")
        .and_then(|w| w.as_u64())
        .context("could not read video width")? as u32;
    let stored_h = stream
        .get("height")
        .and_then(|h| h.as_u64())
        .context("could not read video height")? as u32;

    let rotation = stream
        .get("side_data_list")
        .and_then(|l| l.as_array())
        .and_then(|list| {
            list.iter().find_map(|sd| {
                sd.get("rotation")
                    .and_then(|r| r.as_f64().or_else(|| r.as_i64().map(|i| i as f64)))
            })
        })
        .unwrap_or(0.0);
    let rot = normalize_rotation(rotation);

    let (sar_num, sar_den) = parse_sar(stream.get("sample_aspect_ratio"));
    let needs_setsar = sar_num != sar_den;

    let mut display_w = stored_w;
    let mut display_h = stored_h;
    if sar_num > 0 && sar_den > 0 && sar_num != sar_den {
        display_w = ((stored_w as u64) * sar_num / sar_den).max(1) as u32;
    }
    if rot == 90 || rot == 270 {
        std::mem::swap(&mut display_w, &mut display_h);
    }

    let transfer = stream
        .get("color_transfer")
        .and_then(|t| t.as_str())
        .unwrap_or("");
    let primaries = stream
        .get("color_primaries")
        .and_then(|t| t.as_str())
        .unwrap_or("");
    let is_hdr = transfer.eq_ignore_ascii_case("smpte2084")
        || transfer.contains("2084")
        || primaries.eq_ignore_ascii_case("bt2020");

    let mut audio_codec = None;
    for stream in streams {
        if stream.get("codec_type").and_then(|t| t.as_str()) == Some("audio") {
            audio_codec = stream
                .get("codec_name")
                .and_then(|c| c.as_str())
                .map(|s| s.to_string());
            break;
        }
    }

    Ok(ProbeInfo {
        width: display_w,
        height: display_h,
        duration_secs,
        video_ordinal: ordinal_for_pick,
        needs_setsar,
        is_hdr,
        audio_codec,
    })
}

fn normalize_rotation(deg: f64) -> u32 {
    let mut r = (deg.round() as i64) % 360;
    if r < 0 {
        r += 360;
    }
    match r {
        0 | 90 | 180 | 270 => r as u32,
        _ => 0,
    }
}

fn parse_sar(value: Option<&serde_json::Value>) -> (u64, u64) {
    let Some(s) = value.and_then(|v| v.as_str()) else {
        return (1, 1);
    };
    if s == "N/A" || s.is_empty() || s == "0:0" {
        return (1, 1);
    }
    let mut parts = s.split(':');
    let num = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    let den = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    if num == 0 || den == 0 {
        (1, 1)
    } else {
        (num, den)
    }
}

fn video_stream_label(ordinal: u32) -> String {
    if ordinal == 0 {
        "[0:v]".into()
    } else {
        format!("[0:v:{ordinal}]")
    }
}

fn build_video_filter(
    fill: Fill,
    out_w: u32,
    out_h: u32,
    blur: u32,
    color: &str,
    video_ordinal: u32,
    needs_setsar: bool,
) -> Result<String> {
    let src = video_stream_label(video_ordinal);
    let mut chain_prefix = src;
    if needs_setsar {
        chain_prefix = format!("{chain_prefix}setsar=1,");
    }
    let filter = match fill {
        Fill::Blur => {
            let bw = (out_w / 4).max(2) & !1;
            let bh = (out_h / 4).max(2) & !1;
            let small_blur = (blur / 4).max(1);
            let cblur = (small_blur / 2).max(1);
            format!(
                "{chain_prefix}split=2[bg][fg];\
                 [bg]scale={bw}:{bh}:force_original_aspect_ratio=increase,\
                     crop={bw}:{bh},\
                     boxblur=luma_radius={small_blur}:luma_power=2:chroma_radius={cblur}:chroma_power=2,\
                     scale={w}:{h}[bgb];\
                 [fg]scale={w}:{h}:force_original_aspect_ratio=decrease[fgs];\
                 [bgb][fgs]overlay=(W-w)/2:(H-h)/2:format=auto,format=yuv420p",
                w = out_w,
                h = out_h,
            )
        }
        Fill::Color => {
            let color = fill_color_ffmpeg(color)?;
            format!(
                "{chain_prefix}scale={w}:{h}:force_original_aspect_ratio=decrease,\
                 pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:{color},format=yuv420p",
                w = out_w,
                h = out_h,
            )
        }
    };
    Ok(filter)
}

fn clamp_blur(blur: u32, out_w: u32, out_h: u32) -> u32 {
    let max_dim = out_w.max(out_h).max(2);
    blur.clamp(1, MAX_BLUR).min(max_dim / 2)
}

fn ensure_output_is_mp4(path: &Path) -> Result<()> {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("mp4") => Ok(()),
        Some(ext) => bail!("output must use .mp4 extension (got .{ext})"),
        None => bail!("output path must end with .mp4"),
    }
}

fn ensure_output_differs_from_input(input: &Path, output: &Path) -> Result<()> {
    if paths_refer_to_same_file(input, output)? {
        bail!("output path must differ from input path");
    }
    Ok(())
}

fn paths_refer_to_same_file(a: &Path, b: &Path) -> Result<bool> {
    if a == b {
        return Ok(true);
    }
    let canon_a = canonicalize_existing(a);
    let canon_b = canonicalize_existing(b);
    if let (Some(ca), Some(cb)) = (&canon_a, &canon_b) {
        if ca == cb {
            return Ok(true);
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(ma), Ok(mb)) = (std::fs::metadata(a), std::fs::metadata(b)) {
            if ma.dev() == mb.dev() && ma.ino() == mb.ino() {
                return Ok(true);
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if let (Ok(ma), Ok(mb)) = (std::fs::metadata(a), std::fs::metadata(b)) {
            if ma.file_index() == mb.file_index()
                && ma.volume_serial_number() == mb.volume_serial_number()
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn canonicalize_existing(path: &Path) -> Option<PathBuf> {
    if !path.exists() {
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty())?;
        let parent = parent.canonicalize().ok()?;
        let file = path.file_name()?;
        return Some(parent.join(file));
    }
    path.canonicalize().ok()
}

fn temp_output_path(final_output: &Path) -> Result<PathBuf> {
    let parent = final_output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)
        .with_context(|| format!("failed to create output directory: {}", parent.display()))?;
    let stem = final_output
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into());
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Ok(parent.join(format!(".{stem}.vertify.{nanos}.tmp.mp4")))
}

fn finalize_output(temp: &Path, final_output: &Path, overwrite: bool) -> Result<()> {
    if final_output.exists() {
        if overwrite {
            std::fs::remove_file(final_output).with_context(|| {
                format!(
                    "failed to remove existing output: {}",
                    final_output.display()
                )
            })?;
        } else {
            bail!(
                "output already exists: {} (enable overwrite to replace)",
                final_output.display()
            );
        }
    }
    std::fs::rename(temp, final_output)
        .or_else(|e| {
            if e.kind() == ErrorKind::CrossesDevices {
                std::fs::copy(temp, final_output)?;
                std::fs::remove_file(temp)?;
                Ok(())
            } else {
                Err(e)
            }
        })
        .with_context(|| {
            format!(
                "failed to move {} to {}",
                temp.display(),
                final_output.display()
            )
        })?;
    Ok(())
}

fn was_interrupted(status: &ExitStatus) -> bool {
    if cfg!(unix) {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            return sig == 2 || sig == 15;
        }
    }
    status.code().is_none()
}

static FFMPEG: OnceLock<PathBuf> = OnceLock::new();
static FFPROBE: OnceLock<PathBuf> = OnceLock::new();

fn cached_tool(slot: &OnceLock<PathBuf>, name: &str) -> Result<PathBuf> {
    if let Some(p) = slot.get() {
        return Ok(p.clone());
    }
    let resolved = resolve_tool(name)?;
    Ok(slot.get_or_init(|| resolved).clone())
}

fn ffmpeg_bin() -> Result<PathBuf> {
    cached_tool(&FFMPEG, "ffmpeg")
}

fn ffprobe_bin() -> Result<PathBuf> {
    cached_tool(&FFPROBE, "ffprobe")
}

fn tool_runs(path: &Path) -> bool {
    Command::new(path)
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn resolve_tool(name: &str) -> Result<PathBuf> {
    for candidate in crate::tool_candidates(name) {
        if tool_runs(&candidate) {
            return Ok(candidate);
        }
    }
    bail!(
        "{name} not found. Official releases bundle ffmpeg next to vertify — keep those files together. \
         Developers: install ffmpeg (https://ffmpeg.org) or set VERTIFY_FFMPEG_DIR."
    )
}

pub fn ensure_tools() -> Result<()> {
    let _ = ffmpeg_bin()?;
    let _ = ffprobe_bin()?;
    Ok(())
}

pub fn probe(path: &Path) -> Result<ProbeInfo> {
    probe_impl(path)
}

pub fn validate_options(opts: &ConvertOptions, probe: &ProbeInfo) -> Result<()> {
    if opts.size < MIN_SIZE || opts.size > MAX_SIZE {
        bail!(
            "size must be between {MIN_SIZE} and {MAX_SIZE} (got {})",
            opts.size
        );
    }
    if opts.crf > MAX_CRF {
        bail!("crf must be at most {MAX_CRF} (got {})", opts.crf);
    }
    if opts.fill == Fill::Color && !is_valid_fill_color(&opts.color) {
        bail!("invalid fill color: {}", opts.color);
    }
    if let Some(suffix) = opts.suffix.as_deref() {
        if suffix.is_empty() {
            bail!("suffix must not be empty when set");
        }
        if suffix.contains('/') || suffix.contains('\\') {
            bail!("suffix must not contain path separators");
        }
    }
    let trim_start = parse_time_secs(opts.start.as_deref())?;
    let trim_dur = parse_time_secs(opts.duration.as_deref())?;
    let total = probe.duration_secs;
    if total > 0.0 {
        if let Some(start) = trim_start {
            if start >= total {
                bail!("start ({start:.3}s) is at or beyond input duration ({total:.3}s)",);
            }
        }
        if let (Some(start), Some(dur)) = (trim_start, trim_dur) {
            if start + dur > total + 0.05 {
                bail!("start + duration exceeds input length ({total:.3}s)",);
            }
        }
        if trim_start.is_none() {
            if let Some(dur) = trim_dur {
                if dur > total + 0.05 {
                    bail!("duration ({dur:.3}s) exceeds input length ({total:.3}s)");
                }
            }
        }
    }
    Ok(())
}

pub fn build_plan(opts: &ConvertOptions, probe: &ProbeInfo) -> Result<Plan> {
    validate_options(opts, probe)?;
    let target = crate::resolve_target(opts.to, probe)?;
    let (out_w, out_h) = crate::canvas_size(opts.size, target);
    let already_oriented = match target {
        Target::Vertical => probe.width * 16 == probe.height * 9,
        Target::Horizontal => probe.width * 9 == probe.height * 16,
        Target::Auto => unreachable!(),
    };
    let output = opts.output.clone().unwrap_or_else(|| {
        crate::default_output(
            &opts.input,
            target,
            opts.output_dir.as_deref(),
            opts.suffix.as_deref(),
        )
    });
    ensure_output_is_mp4(&output)?;
    ensure_output_differs_from_input(&opts.input, &output)?;
    let blur = clamp_blur(opts.blur, out_w, out_h);
    let filter = build_video_filter(
        opts.fill,
        out_w,
        out_h,
        blur,
        &opts.color,
        probe.video_ordinal,
        probe.needs_setsar,
    )?;
    Ok(Plan {
        target,
        out_w,
        out_h,
        output,
        already_oriented,
        filter,
        video_ordinal: probe.video_ordinal,
        needs_setsar: probe.needs_setsar,
        is_hdr: probe.is_hdr,
    })
}

pub fn effective_audio_mode(requested: AudioMode, probe: &ProbeInfo) -> AudioMode {
    match requested {
        AudioMode::Aac | AudioMode::None => requested,
        AudioMode::Copy => {
            let Some(codec) = probe.audio_codec.as_deref() else {
                return AudioMode::None;
            };
            if codec.eq_ignore_ascii_case("aac") {
                AudioMode::Copy
            } else {
                AudioMode::Aac
            }
        }
    }
}

pub fn is_valid_fill_color(name_or_hex: &str) -> bool {
    parse_fill_color_impl(name_or_hex).is_some()
}

pub fn parse_fill_color(name_or_hex: &str) -> [u8; 3] {
    parse_fill_color_impl(name_or_hex).unwrap_or([0, 0, 0])
}

fn parse_fill_color_impl(name_or_hex: &str) -> Option<[u8; 3]> {
    if !name_or_hex.is_ascii() {
        return None;
    }
    let s = name_or_hex.trim().to_ascii_lowercase();
    match s.as_str() {
        "black" => Some([0, 0, 0]),
        "white" => Some([255, 255, 255]),
        "red" => Some([255, 0, 0]),
        "green" => Some([0, 128, 0]),
        "blue" => Some([0, 0, 255]),
        "gray" | "grey" => Some([128, 128, 128]),
        _ => {
            let hex = s.trim_start_matches('#');
            if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
            Some([
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
            ])
        }
    }
}

pub fn fill_color_ffmpeg(name_or_hex: &str) -> Result<String> {
    let rgb = parse_fill_color_impl(name_or_hex)
        .ok_or_else(|| anyhow::anyhow!("invalid fill color: {name_or_hex}"))?;
    Ok(format!("0x{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]))
}

fn selected_preset(opts: &ConvertOptions) -> &str {
    if let Some(preset) = opts.preset.as_deref() {
        return preset;
    }
    if opts.fast {
        "ultrafast"
    } else {
        "veryfast"
    }
}

fn base_command(
    opts: &ConvertOptions,
    plan: &Plan,
    preset: &str,
    output: &Path,
    overwrite: bool,
    audio_mode: AudioMode,
) -> Result<Command> {
    let input_path = absolute_path(&opts.input);
    let mut cmd = Command::new(ffmpeg_bin()?);
    if let Some(start) = opts.start.as_deref() {
        cmd.args(["-ss", start]);
    }
    if let Some(duration) = opts.duration.as_deref() {
        cmd.args(["-t", duration]);
    }
    cmd.arg(if overwrite { "-y" } else { "-n" })
        .args([
            "-hide_banner",
            "-loglevel",
            opts.loglevel.as_ffmpeg(),
            "-stats",
        ])
        .arg("-i")
        .arg(&input_path)
        .args(["-map", &format!("0:v:{}", plan.video_ordinal)])
        .args(["-vf", &plan.filter])
        .args(["-c:v", "libx264"])
        .args(["-preset", preset])
        .args(["-crf", &opts.crf.to_string()]);
    if plan.is_hdr {
        cmd.args([
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
            "-colorspace",
            "bt709",
            "-color_range",
            "tv",
        ]);
    }
    if opts.map_metadata {
        cmd.args(["-map_metadata", "0"]);
    }
    if !opts.no_faststart {
        cmd.args(["-movflags", "+faststart"]);
    }
    match audio_mode {
        AudioMode::Copy => {
            cmd.args(["-map", "0:a?"]).args(["-c:a", "copy"]);
        }
        AudioMode::Aac => {
            cmd.args(["-map", "0:a?"])
                .args(["-c:a", "aac", "-b:a", opts.audio_bitrate.as_str()]);
        }
        AudioMode::None => {
            cmd.arg("-an");
        }
    }
    if !opts.ffmpeg_args.is_empty() {
        cmd.args(&opts.ffmpeg_args);
    }
    cmd.arg(output);
    Ok(cmd)
}

fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .unwrap_or_else(|_| path.to_path_buf())
}

pub fn render_command(opts: &ConvertOptions, plan: &Plan) -> Result<String> {
    let probe = probe(&opts.input)?;
    let audio = effective_audio_mode(opts.audio_mode, &probe);
    let preset = selected_preset(opts);
    let cmd = base_command(opts, plan, preset, &plan.output, opts.overwrite, audio)?;
    Ok(render(&cmd))
}

pub fn encode_command(opts: &ConvertOptions, plan: &Plan) -> Result<Command> {
    let probe = probe(&opts.input)?;
    let audio = effective_audio_mode(opts.audio_mode, &probe);
    let preset = selected_preset(opts);
    base_command(opts, plan, preset, &plan.output, opts.overwrite, audio)
}

pub fn prepare_encode(opts: &ConvertOptions) -> Result<EncodeJob> {
    if !opts.input.is_file() {
        bail!("input file not found: {}", opts.input.display());
    }
    ensure_tools()?;
    let probe = probe(&opts.input)?;
    let plan = build_plan(opts, &probe)?;
    if plan.output.exists() && !opts.overwrite && !opts.dry_run {
        bail!(
            "output already exists: {} (enable overwrite to replace)",
            plan.output.display()
        );
    }
    let audio_mode = effective_audio_mode(opts.audio_mode, &probe);
    let preset = selected_preset(opts).to_string();
    let encode_output = if opts.dry_run {
        plan.output.clone()
    } else {
        temp_output_path(&plan.output)?
    };
    Ok(EncodeJob {
        plan,
        audio_mode,
        preset,
        encode_output,
    })
}

pub fn run_encode(opts: &ConvertOptions, job: &EncodeJob) -> Result<PathBuf> {
    if opts.dry_run {
        println!("{}", render_command(opts, &job.plan)?);
        return Ok(job.plan.output.clone());
    }
    if let Some(parent) = job.plan.output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).with_context(|| {
                format!("failed to create output directory: {}", parent.display())
            })?;
        }
    }
    let mut cmd = base_command(
        opts,
        &job.plan,
        &job.preset,
        &job.encode_output,
        true,
        job.audio_mode,
    )?;
    let status = cmd.status().context("failed to launch ffmpeg")?;
    if was_interrupted(&status) {
        let _ = std::fs::remove_file(&job.encode_output);
        bail!("encode cancelled");
    }
    if !status.success() {
        let _ = std::fs::remove_file(&job.encode_output);
        bail!("ffmpeg exited with {status}");
    }
    finalize_output(&job.encode_output, &job.plan.output, opts.overwrite)?;
    Ok(job.plan.output.clone())
}

pub fn convert(opts: &ConvertOptions) -> Result<PathBuf> {
    let job = prepare_encode(opts)?;
    if job.plan.already_oriented {
        eprintln!(
            "warning: input already matches {} ({}×{}); re-encoding",
            match job.plan.target {
                Target::Vertical => "9:16",
                Target::Horizontal => "16:9",
                Target::Auto => "auto",
            },
            job.plan.out_w,
            job.plan.out_h
        );
    }
    run_encode(opts, &job)
}

#[derive(Serialize)]
struct JsonPlan<'a> {
    target: &'a str,
    output_width: u32,
    output_height: u32,
    output_path: String,
    fill: &'a str,
}

pub fn render_json_plan(plan: &Plan, fill: Fill) -> String {
    let target = match plan.target {
        Target::Vertical => "9:16",
        Target::Horizontal => "16:9",
        Target::Auto => "auto",
    };
    let fill_s = match fill {
        Fill::Blur => "blur",
        Fill::Color => "color",
    };
    let payload = JsonPlan {
        target,
        output_width: plan.out_w,
        output_height: plan.out_h,
        output_path: plan.output.to_string_lossy().into_owned(),
        fill: fill_s,
    };
    serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into())
}

pub fn render(cmd: &Command) -> String {
    let mut parts = Vec::new();
    parts.push(shell_quote(&cmd.get_program().to_string_lossy()));
    for a in cmd.get_args() {
        parts.push(shell_quote(&a.to_string_lossy()));
    }
    parts.join(" ")
}

pub fn shell_quote(arg: &str) -> String {
    if arg.is_empty() {
        return "''".into();
    }
    if arg.chars().all(|c| {
        c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ':' | '=' | '+' | ',')
    }) && !arg.starts_with('-')
    {
        return arg.to_string();
    }
    if cfg!(windows) {
        if !arg.contains([' ', '\t', '"']) {
            return arg.to_string();
        }
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        let mut s = String::from("'");
        for c in arg.chars() {
            if c == '\'' {
                s.push_str("'\\''");
            } else {
                s.push(c);
            }
        }
        s.push('\'');
        s
    }
}

pub fn ffmpeg_bin_for_preview() -> Result<PathBuf> {
    ffmpeg_bin()
}

#[cfg(test)]
pub fn build_video_filter_for_test(
    fill: Fill,
    out_w: u32,
    out_h: u32,
    blur: u32,
    video_ordinal: u32,
    needs_setsar: bool,
) -> Result<String> {
    build_video_filter(
        fill,
        out_w,
        out_h,
        blur,
        "black",
        video_ordinal,
        needs_setsar,
    )
}
