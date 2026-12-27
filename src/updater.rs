//! Self-updater powered by GitHub Releases with strict SHA-256 verification.

use std::io::Read;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const REPO_SLUG: &str = "qutlawsoasis-debug/ak820-max-control";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(windows)]
pub const ASSET_NAME: &str = "ak820-max-control-windows-x64.exe";
#[cfg(windows)]
pub const SUMS_NAME: &str = "SHA256SUMS-windows.txt";

#[cfg(not(windows))]
pub const ASSET_NAME: &str = "ak820-max-control-linux-x64";
#[cfg(not(windows))]
pub const SUMS_NAME: &str = "SHA256SUMS-linux.txt";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub html_url: String,
    pub asset_url: String,
    pub sums_url: Option<String>,
    pub asset_size: u64,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Checking,
    UpToDate(String),
    Available(ReleaseInfo),
    Progress { downloaded: u64, total: u64 },
    Restarting,
    Error(String),
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Remove any leftover `<exe>.old` created during a previous self-update.
pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = old_exe_path(&exe);
        if old.exists() {
            let _ = std::fs::remove_file(old);
        }
    }
}

fn old_exe_path(exe: &std::path::Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

fn temp_exe_path(exe: &std::path::Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".update.tmp");
    exe.with_file_name(name)
}

pub fn parse_semver(s: &str) -> Option<(u32, u32, u32)> {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    let main = clean.split('-').next()?;
    let mut parts = main.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    match (parse_semver(remote), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

pub fn parse_expected_sha256(sums_text: &str, target_file: &str) -> Option<String> {
    for line in sums_text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut iter = line.split_whitespace();
        let hash = iter.next()?;
        let fname = iter.next()?.trim_start_matches('*');
        if fname.eq_ignore_ascii_case(target_file) && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_lowercase());
        }
    }
    None
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(30))
        .user_agent(&format!("ak820-max-control/{CURRENT_VERSION}"))
        .build()
}

pub fn spawn_check(silent_errors: bool) -> Receiver<UpdateEvent> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("ak820-update-check".into())
        .spawn(move || {
            let _ = tx.send(UpdateEvent::Checking);
            match fetch_latest() {
                Ok(Some(info)) => {
                    let _ = tx.send(UpdateEvent::Available(info));
                }
                Ok(None) => {
                    let _ = tx.send(UpdateEvent::UpToDate(CURRENT_VERSION.to_string()));
                }
                Err(e) => {
                    if !silent_errors {
                        let _ = tx.send(UpdateEvent::Error(e.to_string()));
                    } else {
                        let _ = tx.send(UpdateEvent::UpToDate(CURRENT_VERSION.to_string()));
                    }
                }
            }
        })
        .expect("spawn update check thread");
    rx
}

fn fetch_latest() -> Result<Option<ReleaseInfo>> {
    let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
    let resp = http_agent()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .context("Failed to reach GitHub Releases")?;
    let rel: GhRelease = resp.into_json().context("Invalid GitHub release JSON")?;
    if !is_newer(&rel.tag_name, CURRENT_VERSION) {
        return Ok(None);
    }
    let asset = rel
        .assets
        .iter()
        .find(|a| a.name == ASSET_NAME)
        .ok_or_else(|| anyhow!("Release {} does not contain {ASSET_NAME}", rel.tag_name))?;
    let sums_url = rel
        .assets
        .iter()
        .find(|a| a.name == SUMS_NAME)
        .map(|a| a.browser_download_url.clone());

    Ok(Some(ReleaseInfo {
        version: rel.tag_name.trim_start_matches(['v', 'V']).to_string(),
        tag: rel.tag_name,
        html_url: rel.html_url,
        asset_url: asset.browser_download_url.clone(),
        sums_url,
        asset_size: asset.size,
        notes: rel.body,
    }))
}

pub fn spawn_install(info: ReleaseInfo) -> Receiver<UpdateEvent> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("ak820-update-install".into())
        .spawn(move || {
            if let Err(e) = download_and_swap(&info, &tx) {
                let _ = tx.send(UpdateEvent::Error(e.to_string()));
            }
        })
        .expect("spawn update install thread");
    rx
}

fn download_and_swap(info: &ReleaseInfo, tx: &mpsc::Sender<UpdateEvent>) -> Result<()> {
    let agent = http_agent();

    let sums_url = info
        .sums_url
        .as_deref()
        .ok_or_else(|| anyhow!("Release {} is missing {SUMS_NAME} checksum file", info.tag))?;
    let sums_text = agent
        .get(sums_url)
        .call()
        .context("Failed to download SHA-256 checksums")?
        .into_string()
        .context("Invalid checksums text")?;
    let expected_hash = parse_expected_sha256(&sums_text, ASSET_NAME)
        .ok_or_else(|| anyhow!("No SHA-256 entry for {ASSET_NAME} in {SUMS_NAME}"))?;

    let exe = std::env::current_exe().context("Cannot locate running executable")?;
    let tmp = temp_exe_path(&exe);
    let old = old_exe_path(&exe);

    let resp = agent
        .get(&info.asset_url)
        .call()
        .context("Failed to download update binary")?;
    let total = resp
        .header("content-length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(info.asset_size);

    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&tmp)
        .with_context(|| format!("Cannot write update file next to {}. Move the app to a writable folder.", exe.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 32 * 1024];
    let mut downloaded = 0u64;
    let mut last_report = 0u64;

    loop {
        let n = reader.read(&mut buf).context("Download interrupted")?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buf[..n]).context("Failed writing update file")?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;
        if downloaded - last_report >= 64 * 1024 || downloaded == total {
            last_report = downloaded;
            let _ = tx.send(UpdateEvent::Progress { downloaded, total });
        }
    }
    drop(file);

    let actual_hash = format!("{:x}", hasher.finalize());
    if actual_hash != expected_hash {
        let _ = std::fs::remove_file(&tmp);
        bail!("SHA-256 mismatch (expected {expected_hash}, got {actual_hash})");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&tmp)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&tmp, perms)?;
    }

    if old.exists() {
        let _ = std::fs::remove_file(&old);
    }
    std::fs::rename(&exe, &old).context("Failed to move current executable aside")?;
    if let Err(e) = std::fs::rename(&tmp, &exe) {
        let _ = std::fs::rename(&old, &exe);
        let _ = std::fs::remove_file(&tmp);
        return Err(e).context("Failed to place new executable");
    }

    std::process::Command::new(&exe)
        .arg("--restarted")
        .spawn()
        .context("Updated successfully, but failed to restart automatically")?;

    let _ = tx.send(UpdateEvent::Restarting);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison() {
        assert!(is_newer("v0.3.0", "0.2.0"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(is_newer("v0.2.1", "0.2.0"));
        assert!(!is_newer("v0.2.0", "0.2.0"));
        assert!(!is_newer("v0.1.9", "0.2.0"));
        assert!(!is_newer("bad", "0.2.0"));
    }

    #[test]
    fn parse_sha256sums_handles_formats() {
        let sample = "\
            0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  ak820-max-control-windows-x64.exe\n\
            fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210 *ak820-max-control-windows-x64.zip\n";
        assert_eq!(
            parse_expected_sha256(sample, "ak820-max-control-windows-x64.exe").as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert_eq!(
            parse_expected_sha256(sample, "ak820-max-control-windows-x64.zip").as_deref(),
            Some("fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210")
        );
        assert!(parse_expected_sha256(sample, "missing.exe").is_none());
    }
}
