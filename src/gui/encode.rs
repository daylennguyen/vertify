use crate::{build_plan, encode_command, ensure_tools, probe, AudioMode, ConvertOptions, Plan};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn run_encode_job(
    opts: ConvertOptions,
    cancel: Arc<AtomicBool>,
    on_progress: impl Fn(f32) + Send,
) -> Result<PathBuf, String> {
    ensure_tools().map_err(|e| e.to_string())?;
    let probe = probe(&opts.input).map_err(|e| e.to_string())?;
    let plan = build_plan(&opts, &probe).map_err(|e| e.to_string())?;
    if plan.output.exists() && !opts.overwrite {
        return Err(format!(
            "output already exists: {} (enable overwrite to replace)",
            plan.output.display()
        ));
    }
    if let Some(parent) = plan.output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let duration_us = (probe.duration_secs.max(0.1) * 1_000_000.0) as u64;
    match run_once(&opts, &plan, duration_us, &cancel, &on_progress) {
        Ok(()) => Ok(plan.output),
        Err(msg) => {
            if opts.audio_mode == AudioMode::Copy {
                let mut retry = opts.clone();
                retry.overwrite = true;
                retry.audio_mode = AudioMode::Aac;
                if run_once(&retry, &plan, duration_us, &cancel, &on_progress).is_ok() {
                    return Ok(plan.output);
                }
            }
            Err(msg)
        }
    }
}

fn run_once(
    opts: &ConvertOptions,
    plan: &Plan,
    duration_us: u64,
    cancel: &Arc<AtomicBool>,
    on_progress: &impl Fn(f32),
) -> Result<(), String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("Encode cancelled".into());
    }
    let base = encode_command(opts, plan).map_err(|e| e.to_string())?;
    let program = base.get_program().to_owned();
    let args: Vec<std::ffi::OsString> = base.get_args().map(|a| a.to_owned()).collect();
    let mut child: Child = std::process::Command::new(program)
        .args(["-nostdin", "-progress", "pipe:1"])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to launch ffmpeg: {e}"))?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let mut stderr_buf = Vec::new();
    if let Some(out) = stdout {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if cancel.load(Ordering::SeqCst) {
                let _ = child.kill();
                return Err("Encode cancelled".into());
            }
            if let Some(ms) = line.strip_prefix("out_time_ms=") {
                if let Ok(out_us) = ms.trim().parse::<u64>() {
                    on_progress((out_us as f32 / duration_us as f32).clamp(0.0, 1.0));
                }
            }
        }
    }
    let status = child
        .wait()
        .map_err(|e| format!("ffmpeg wait failed: {e}"))?;
    if let Some(mut e) = stderr {
        let _ = e.read_to_end(&mut stderr_buf);
    }
    if status.success() {
        on_progress(1.0);
        Ok(())
    } else {
        let tail = String::from_utf8_lossy(&stderr_buf);
        Err(tail
            .lines()
            .rfind(|l| !l.trim().is_empty())
            .unwrap_or("ffmpeg failed")
            .to_string())
    }
}
