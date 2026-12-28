//! Self-update: check GitHub Releases and replace the running binary.
//!
//! Uses `curl` (always available on the supported platforms) to avoid adding
//! an HTTP-client dependency. JSON is extracted with simple string scanning —
//! the GitHub API response format is stable enough that a full JSON parser
//! would be overkill here.

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// A single release asset (archive file) from the GitHub Releases API.
#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseAsset {
    /// File name, e.g. `vertify-v0.2.0-abc1234-linux-x64.tar.gz`
    pub name: String,
    /// Direct download URL.
    pub browser_download_url: String,
}

/// Parsed information from the latest GitHub release.
#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    /// Semver string extracted from the tag, e.g. `"0.2.0"`.
    pub version: String,
    /// All release assets.
    pub assets: Vec<ReleaseAsset>,
}

/// Default GitHub Releases API endpoint.
///
/// Override with `VERTIFY_UPDATE_URL` in **debug builds only** (tests).
const RELEASES_URL: &str = "https://api.github.com/repos/daylennguyen/vertify/releases/latest";

// ── Public API ──────────────────────────────────────────────────────────────

/// Return the compile-time package version (`CARGO_PKG_VERSION`).
pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Return `true` when `latest` is a strictly higher semver than `current`.
///
/// Comparison is major.minor.patch; pre-release suffixes are ignored.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

/// Choose the release asset that matches the current platform, if any.
///
/// Asset-name conventions (from `release.yml`):
/// - Linux x64   → `*-linux-x64.tar.gz`
/// - Windows x64 → `*-windows-x64.zip`
/// - macOS arm64 → `*-macos-arm64.tar.gz`
///
/// Installer `.exe` files are excluded.
pub fn select_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    let suffix = platform_asset_suffix()?;
    assets.iter().find(|a| {
        a.name.contains(suffix) && !a.name.ends_with(".exe") && a.name != "SHA256SUMS.txt"
    })
}

/// Fetch the latest release from GitHub (or `VERTIFY_UPDATE_URL` in debug builds).
///
/// Requires `curl` to be available on `PATH`.
pub fn fetch_latest_release() -> Result<ReleaseInfo> {
    let url = releases_api_url();
    ensure_https(&url)?;

    let out = curl_get(&url, 15, None)?;

    if !out.status.success() {
        bail!(
            "curl failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }

    let body = String::from_utf8_lossy(&out.stdout);
    parse_release_json(&body)
}

/// Download `asset`, verify `SHA256SUMS.txt`, extract binaries, and replace the
/// installation next to `std::env::current_exe()` (CLI + GUI).
pub fn download_and_replace(release: &ReleaseInfo, asset: &ReleaseAsset) -> Result<()> {
    let current_exe = env::current_exe().context("could not determine current executable path")?;

    #[cfg(target_os = "windows")]
    clean_old_windows_binary(&current_exe);

    let tmp_dir = secure_temp_dir()?;
    let _guard = TempDirGuard(tmp_dir.clone());

    let archive_name = Path::new(&asset.name)
        .file_name()
        .context("invalid asset name")?
        .to_owned();
    let archive_path = tmp_dir.join(archive_name);

    ensure_https(&asset.browser_download_url)?;
    curl_download(&asset.browser_download_url, &archive_path, 600)?;

    if let Some(sums) = find_checksums_asset(&release.assets) {
        verify_release_checksum(sums, &asset.name, &archive_path)?;
    } else {
        bail!("release is missing SHA256SUMS.txt — refusing to install without checksums");
    }

    let extract_dir = tmp_dir.join("extracted");
    fs::create_dir_all(&extract_dir)?;
    extract_archive(&archive_path, &extract_dir)?;

    let targets = installation_binary_names(&current_exe);
    for target_name in &targets {
        let new_binary = find_file_in_dir(&extract_dir, target_name)
            .with_context(|| format!("could not find {} in the downloaded archive", target_name))?;
        let dest = current_exe
            .parent()
            .context("executable has no parent directory")?
            .join(target_name);
        replace_exe(&new_binary, &dest)?;
    }

    Ok(())
}

// ── Internal helpers ─────────────────────────────────────────────────────────

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn secure_temp_dir() -> Result<PathBuf> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("vertify-update-{}-{nonce:x}", std::process::id()));
    fs::create_dir_all(&dir)
        .with_context(|| format!("could not create temp dir {}", dir.display()))?;
    Ok(dir)
}

fn releases_api_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = env::var("VERTIFY_UPDATE_URL") {
        return url;
    }
    RELEASES_URL.to_string()
}

fn ensure_https(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        bail!("refusing non-HTTPS URL");
    }
    let host = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("");
    if !host.ends_with("github.com") && !cfg!(debug_assertions) {
        bail!("refusing non-GitHub download URL");
    }
    Ok(())
}

fn curl_get(
    url: &str,
    max_time_secs: u32,
    out_path: Option<&Path>,
) -> Result<std::process::Output> {
    ensure_https(url)?;
    let mut cmd = Command::new("curl");
    cmd.args([
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--tlsv1.2",
        "--max-time",
        &max_time_secs.to_string(),
        "--user-agent",
        &format!("vertify/{}", current_version()),
        url,
    ]);
    if let Some(path) = out_path {
        cmd.args(["-o"]).arg(path);
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    cmd.output()
        .context("could not run curl — is it installed?")
}

fn curl_download(url: &str, dest: &Path, max_time_secs: u32) -> Result<()> {
    let out = curl_get(url, max_time_secs, Some(dest))?;
    if !out.status.success() {
        bail!(
            "download failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

fn platform_asset_suffix() -> Option<&'static str> {
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    {
        #[cfg(target_arch = "x86_64")]
        return Some("linux-x64");
        #[cfg(target_arch = "aarch64")]
        return Some("linux-arm64");
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        return Some("windows-x64");
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        return Some("macos-arm64");
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        return Some("macos-x64");
    }
    #[cfg(not(any(
        all(
            target_os = "linux",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ),
        all(target_os = "windows", target_arch = "x86_64"),
        all(
            target_os = "macos",
            any(target_arch = "aarch64", target_arch = "x86_64")
        )
    )))]
    {
        None
    }
}

fn installation_binary_names(current_exe: &Path) -> Vec<String> {
    let current = current_exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("vertify")
        .to_string();

    let companion = match current.as_str() {
        "vertify" => "vertify-gui".to_string(),
        "vertify-gui" => "vertify".to_string(),
        "vertify.exe" => "vertify-gui.exe".to_string(),
        "vertify-gui.exe" => "vertify.exe".to_string(),
        other => return vec![other.to_string()],
    };

    vec![current, companion]
}

fn find_checksums_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    assets.iter().find(|a| a.name == "SHA256SUMS.txt")
}

fn verify_release_checksum(
    sums_asset: &ReleaseAsset,
    archive_name: &str,
    archive_path: &Path,
) -> Result<()> {
    let tmp = secure_temp_dir()?;
    let sums_path = tmp.join("SHA256SUMS.txt");
    curl_download(&sums_asset.browser_download_url, &sums_path, 60)?;
    let body = fs::read_to_string(&sums_path).context("could not read SHA256SUMS.txt")?;
    let expected = parse_sha256sums_line(&body, archive_name)
        .with_context(|| format!("SHA256SUMS.txt has no entry for {archive_name}"))?;
    let actual = sha256_file(archive_path)?;
    if actual != expected {
        bail!("archive checksum mismatch for {archive_name}");
    }
    Ok(())
}

fn parse_sha256sums_line(body: &str, archive_name: &str) -> Option<String> {
    for line in body.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?;
        if name == archive_name {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn sha256_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn parse_semver(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.trim_start_matches('v');
    let s = s.split('-').next().unwrap_or(s);
    let mut parts = s.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next()?.parse().ok()?;
    let patch: u32 = parts.next()?.parse().ok()?;
    Some((major, minor, patch))
}

/// Parse the GitHub Releases API JSON response.
fn parse_release_json(json: &str) -> Result<ReleaseInfo> {
    let tag_name = extract_json_string(json, "tag_name")
        .context("could not find tag_name in GitHub API response")?;
    let version = parse_semver(&tag_name)
        .map(|(ma, mi, pa)| format!("{ma}.{mi}.{pa}"))
        .context("could not parse semver from tag")?;

    let assets = parse_assets(json);
    Ok(ReleaseInfo { version, assets })
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":", key);
    let colon_pos = json.find(&needle)? + needle.len();
    let rest = json[colon_pos..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut value = String::new();
    let mut escaped = false;
    for c in rest.chars() {
        if escaped {
            value.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            break;
        } else {
            value.push(c);
        }
    }
    Some(value)
}

fn find_last_json_string(s: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":", key);
    let mut last = None;
    let mut pos = 0;
    while let Some(rel) = s[pos..].find(&needle) {
        let abs = pos + rel + needle.len();
        let rest = s[abs..].trim_start();
        if let Some(rest) = rest.strip_prefix('"') {
            let mut value = String::new();
            let mut escaped = false;
            for c in rest.chars() {
                if escaped {
                    value.push(c);
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    break;
                } else {
                    value.push(c);
                }
            }
            last = Some(value);
        }
        pos = pos + rel + needle.len();
    }
    last
}

fn parse_assets(json: &str) -> Vec<ReleaseAsset> {
    let mut assets = Vec::new();
    let marker = "\"browser_download_url\"";
    let mut pos = 0;
    while let Some(rel) = json[pos..].find(marker) {
        let abs = pos + rel;
        let url = extract_json_string(&json[abs..], "browser_download_url").unwrap_or_default();

        let window_start = abs.saturating_sub(2048);
        let window = &json[window_start..abs];
        if let Some(name) = find_last_json_string(window, "name") {
            if !name.is_empty() && !url.is_empty() {
                assets.push(ReleaseAsset {
                    name,
                    browser_download_url: url,
                });
            }
        }

        pos = abs + 1;
    }
    assets
}

fn extract_archive(archive: &Path, dest: &Path) -> Result<()> {
    let name = archive.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        extract_tar_gz(archive, dest)
    } else if name.ends_with(".zip") {
        extract_zip(archive, dest)
    } else {
        bail!("unknown archive format: {}", name);
    }
}

fn extract_tar_gz(archive: &Path, dest: &Path) -> Result<()> {
    let status = Command::new("tar")
        .args(["-xzf"])
        .arg(archive)
        .arg("-C")
        .arg(dest)
        .status()
        .context("could not run tar (install tar or update manually)")?;
    if !status.success() {
        bail!("tar extraction failed");
    }
    Ok(())
}

fn extract_zip(archive: &Path, dest: &Path) -> Result<()> {
    let status = Command::new("tar")
        .args(["-xf"])
        .arg(archive)
        .arg("-C")
        .arg(dest)
        .status()
        .context("could not run tar for zip extraction")?;
    if !status.success() {
        bail!("zip extraction failed");
    }
    Ok(())
}

fn find_file_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_file_in_dir(&path, name) {
                return Some(found);
            }
        } else if path.file_name().and_then(|n| n.to_str()) == Some(name) {
            return Some(path);
        }
    }
    None
}

fn replace_exe(new_binary: &Path, current_exe: &Path) -> Result<()> {
    let parent = current_exe
        .parent()
        .context("executable has no parent directory")?;
    let exe_filename = current_exe
        .file_name()
        .context("executable has no filename")?
        .to_string_lossy();

    let staging = parent.join(format!(".{}.new", exe_filename));
    fs::copy(new_binary, &staging).context("failed to stage new binary")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&staging, fs::Permissions::from_mode(0o755))
            .context("failed to set executable permissions")?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        fs::rename(&staging, current_exe).context("failed to replace binary")?;
    }

    #[cfg(target_os = "windows")]
    {
        let old_path = parent.join(format!("{}.old", exe_filename));
        let _ = fs::remove_file(&old_path);
        if current_exe.exists() {
            fs::rename(current_exe, &old_path)
                .context("failed to move current executable aside")?;
        }
        fs::rename(&staging, current_exe).context("failed to put new executable in place")?;
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn clean_old_windows_binary(current_exe: &Path) {
    if let Some(parent) = current_exe.parent() {
        if let Some(name) = current_exe.file_name().and_then(|n| n.to_str()) {
            let old = parent.join(format!("{}.old", name));
            let _ = fs::remove_file(old);
        }
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_newer_detects_upgrade() {
        assert!(is_newer("0.2.0", "0.1.1"));
        assert!(is_newer("1.0.0", "0.9.99"));
        assert!(is_newer("0.1.2", "0.1.1"));
    }

    #[test]
    fn is_newer_equal_is_not_newer() {
        assert!(!is_newer("0.1.1", "0.1.1"));
    }

    #[test]
    fn is_newer_older_is_not_newer() {
        assert!(!is_newer("0.1.0", "0.1.1"));
        assert!(!is_newer("0.0.9", "0.1.0"));
    }

    #[test]
    fn is_newer_strips_v_prefix_and_sha_slug() {
        assert!(is_newer("0.2.0-abc1234", "0.1.1"));
        assert!(!is_newer("0.1.1-xyz9999", "0.1.1"));
    }

    #[test]
    fn is_newer_pure_semver_tag() {
        assert!(is_newer("v0.2.0", "0.1.1"));
    }

    #[test]
    fn current_version_matches_cargo_pkg_version() {
        let cv = current_version();
        assert!(!cv.is_empty());
        assert_eq!(cv, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn select_asset_finds_platform_archive() {
        let assets = vec![
            ReleaseAsset {
                name: "vertify-v0.2.0-abc-linux-x64.tar.gz".into(),
                browser_download_url: "https://github.com/example/linux.tar.gz".into(),
            },
            ReleaseAsset {
                name: "vertify-v0.2.0-abc-windows-x64.zip".into(),
                browser_download_url: "https://github.com/example/windows.zip".into(),
            },
            ReleaseAsset {
                name: "VertifySetup-0.2.0-abc-windows-x64.exe".into(),
                browser_download_url: "https://github.com/example/setup.exe".into(),
            },
            ReleaseAsset {
                name: "vertify-v0.2.0-abc-macos-arm64.tar.gz".into(),
                browser_download_url: "https://github.com/example/macos.tar.gz".into(),
            },
        ];

        let found = select_asset(&assets);

        #[cfg(target_os = "linux")]
        assert_eq!(
            found.map(|a| a.name.as_str()),
            Some("vertify-v0.2.0-abc-linux-x64.tar.gz")
        );

        #[cfg(target_os = "windows")]
        assert_eq!(
            found.map(|a| a.name.as_str()),
            Some("vertify-v0.2.0-abc-windows-x64.zip")
        );

        #[cfg(target_os = "macos")]
        assert_eq!(
            found.map(|a| a.name.as_str()),
            Some("vertify-v0.2.0-abc-macos-arm64.tar.gz")
        );
    }

    #[test]
    fn select_asset_skips_installer_exe() {
        let assets = vec![ReleaseAsset {
            name: "VertifySetup-0.2.0-abc-windows-x64.exe".into(),
            browser_download_url: "https://github.com/example/setup.exe".into(),
        }];
        #[cfg(target_os = "windows")]
        assert!(select_asset(&assets).is_none());
        #[cfg(not(target_os = "windows"))]
        let _ = assets;
    }

    #[test]
    fn parse_release_json_extracts_version_and_assets() {
        let json = r#"{
  "tag_name": "v0.2.0",
  "name": "v0.2.0",
  "assets": [
    {
      "name": "vertify-v0.2.0-abc1234-linux-x64.tar.gz",
      "browser_download_url": "https://github.com/example/linux.tar.gz"
    },
    {
      "name": "SHA256SUMS.txt",
      "browser_download_url": "https://github.com/example/SHA256SUMS.txt"
    }
  ]
}"#;
        let info = parse_release_json(json).unwrap();
        assert_eq!(info.version, "0.2.0");
        assert_eq!(info.assets.len(), 2);
    }

    #[test]
    fn extract_json_string_handles_basic_key() {
        let json = r#"{"tag_name":"v0.1.1","other":"val"}"#;
        assert_eq!(
            extract_json_string(json, "tag_name").as_deref(),
            Some("v0.1.1")
        );
    }

    #[test]
    fn parse_sha256sums_finds_archive() {
        let body = "deadbeef  other.zip\nabcdef01  my.tar.gz\n";
        assert_eq!(
            parse_sha256sums_line(body, "my.tar.gz").as_deref(),
            Some("abcdef01")
        );
    }

    #[test]
    fn installation_binary_names_pairs_cli_and_gui() {
        let names = installation_binary_names(Path::new("/usr/bin/vertify"));
        assert_eq!(names, vec!["vertify", "vertify-gui"]);
    }
}
