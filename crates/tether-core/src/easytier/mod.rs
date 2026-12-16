use std::fs;
use std::io::Read;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::{
    deterministic_member_ip_with_seed, TetherConfig, ASSIST_HELPER_IP, ASSIST_TARGET_IP,
    PROTECTED_RPC_PORT,
};
use crate::error::{Result, TetherError};
use crate::platform::current_platform;
use crate::rustdesk::{self, RUSTDESK_DIRECT_PORT};
use crate::ssh;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[allow(unused_mut)]
fn hidden_cmd<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

const EASYTIER_RELEASES_API: &str =
    "https://api.github.com/repos/EasyTier/EasyTier/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EasyTierBinaries {
    pub core: PathBuf,
    pub cli: PathBuf,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshPeerInfo {
    pub hostname: String,
    pub ipv4: String,
    pub cidr: String,
    pub cost: String,
    pub lat_ms: String,
    pub loss_rate: String,
    pub tunnel_proto: String,
    pub nat_type: String,
    pub version: String,
    pub is_local: bool,
    pub is_public_server: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalNodeStatus {
    pub running: bool,
    pub rpc_portal: String,
    pub ipv4_addr: Option<String>,
    pub hostname: Option<String>,
    pub version: Option<String>,
    pub peer_count: usize,
    pub pid: Option<u32>,
    pub no_tun: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PortForwardEntry {
    pub proto: String,
    pub bind_addr: String,
    pub dst_addr: String,
}

const WINDOWS_REQUIRED_SIDECARS: &[&str] = &["Packet.dll", "wintun.dll"];

/// Returns true if `file_name` is a Windows EasyTier runtime sidecar library/driver (`.dll` / `.sys`),
/// such as `Packet.dll`, `wintun.dll`, or `WinDivert64.sys`.
pub fn is_windows_runtime_sidecar(file_name: &str) -> bool {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    ext.eq_ignore_ascii_case("dll") || ext.eq_ignore_ascii_case("sys")
}

/// Case-insensitive file presence check inside `dir`.
fn dir_has_file_ci(dir: &Path, expected_name: &str) -> bool {
    if dir.join(expected_name).is_file() {
        return true;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        entry
            .file_name()
            .to_str()
            .map(|n| n.eq_ignore_ascii_case(expected_name))
            .unwrap_or(false)
            && entry.path().is_file()
    })
}

/// Returns any required Windows runtime sidecar DLLs (`Packet.dll`, `wintun.dll`) missing from `dir`.
pub fn missing_windows_sidecars_in_dir(dir: &Path) -> Vec<&'static str> {
    WINDOWS_REQUIRED_SIDECARS
        .iter()
        .copied()
        .filter(|name| !dir_has_file_ci(dir, name))
        .collect()
}

/// On Windows, reports required runtime DLLs (`Packet.dll`, `wintun.dll`) missing next to
/// `~/.tetherdesk/bin/easytier-core.exe`. Always returns empty on non-Windows platforms.
pub fn missing_windows_runtime_files(cfg: &TetherConfig) -> Vec<&'static str> {
    #[cfg(windows)]
    {
        let bin_dir = cfg.bin_dir();
        let local_core = bin_dir.join(exe_name("easytier-core"));
        if local_core.is_file() {
            return missing_windows_sidecars_in_dir(&bin_dir);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = cfg;
    }
    Vec::new()
}

#[cfg(windows)]
fn system32_has_packet_dll() -> bool {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    dir_has_file_ci(&PathBuf::from(root).join("System32"), "Packet.dll")
}

/// On Windows, `easytier-core.exe` statically imports `packet.dll`. Verifying its presence before
/// launching avoids the blocking Windows loader error dialog ("packet.dll was not found").
fn windows_core_has_packet_dll(core_path: &Path) -> bool {
    #[cfg(windows)]
    {
        let beside_core = core_path
            .parent()
            .map(|dir| dir_has_file_ci(dir, "Packet.dll"))
            .unwrap_or(false);
        beside_core || system32_has_packet_dll()
    }
    #[cfg(not(windows))]
    {
        let _ = core_path;
        true
    }
}

/// Locates `easytier-core` and `easytier-cli` in `~/.tetherdesk/bin` first, then standard PATH/system locations.
pub fn find_binaries(cfg: &TetherConfig) -> Option<EasyTierBinaries> {
    let bin_dir = cfg.bin_dir();
    let local_core = bin_dir.join(exe_name("easytier-core"));
    let local_cli = bin_dir.join(exe_name("easytier-cli"));
    if local_core.exists() && local_cli.exists() && windows_core_has_packet_dll(&local_core) {
        let version = query_binary_version(&local_core);
        return Some(EasyTierBinaries {
            core: local_core,
            cli: local_cli,
            version,
        });
    }

    let core = find_in_system_paths("easytier-core")?;
    let cli = find_in_system_paths("easytier-cli")?;
    if !windows_core_has_packet_dll(&core) {
        return None;
    }
    let version = query_binary_version(&core);
    Some(EasyTierBinaries { core, cli, version })
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

fn find_in_system_paths(name: &str) -> Option<PathBuf> {
    let target = exe_name(name);
    for dir in ["/usr/local/bin", "/opt/homebrew/bin", "/usr/bin"] {
        let p = Path::new(dir).join(&target);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let p = dir.join(&target);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

pub fn query_binary_version(bin: &Path) -> Option<String> {
    let out = hidden_cmd(bin).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Ensures `easytier-core`, `easytier-cli`, and (on Windows) runtime DLLs (`Packet.dll`, `wintun.dll`)
/// are available; if missing or incomplete, downloads them directly from official EasyTier GitHub Releases
/// (no 3rd-party mirrors, respects system proxy env vars).
pub async fn ensure_binaries(cfg: &TetherConfig) -> Result<EasyTierBinaries> {
    if let Some(bins) = find_binaries(cfg) {
        #[cfg(windows)]
        {
            let bin_dir = cfg.bin_dir();
            if bins.core.parent() == Some(bin_dir.as_path())
                && !missing_windows_sidecars_in_dir(&bin_dir).is_empty()
            {
                return download_official_binaries_inner(&bin_dir, true).await;
            }
        }
        return Ok(bins);
    }
    download_official_binaries(&cfg.bin_dir()).await
}

/// Downloads official `easytier-core`, `easytier-cli`, and platform runtime sidecars (e.g. Windows
/// `Packet.dll`, `wintun.dll`, `WinDivert64.sys`) from GitHub Releases into `dest_dir`.
pub async fn download_official_binaries(dest_dir: &Path) -> Result<EasyTierBinaries> {
    download_official_binaries_inner(dest_dir, false).await
}

async fn download_official_binaries_inner(
    dest_dir: &Path,
    preserve_locked_exes: bool,
) -> Result<EasyTierBinaries> {
    let platform = current_platform();
    let asset_prefix = platform.easytier_asset_prefix()?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent("TetherDesk/0.1")
        .build()?;

    let release: serde_json::Value = client
        .get(EASYTIER_RELEASES_API)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let assets = release
        .get("assets")
        .and_then(|v| v.as_array())
        .ok_or_else(|| TetherError::EasyTier("GitHub release response missing assets".into()))?;

    let asset = assets
        .iter()
        .find(|a| {
            a.get("name")
                .and_then(|n| n.as_str())
                .map(|name| name.starts_with(&asset_prefix) && name.ends_with(".zip"))
                .unwrap_or(false)
        })
        .ok_or_else(|| {
            TetherError::EasyTier(format!(
                "no official EasyTier release archive matching `{asset_prefix}-*.zip`"
            ))
        })?;

    let download_url = asset
        .get("browser_download_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| {
            TetherError::EasyTier("release asset missing browser_download_url".into())
        })?;

    let expected_digest = asset
        .get("digest")
        .and_then(|d| d.as_str())
        .and_then(|s| s.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase);

    let zip_bytes = client
        .get(download_url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    if let Some(expected) = expected_digest {
        let actual = hex::encode(Sha256::digest(&zip_bytes));
        if actual != expected {
            return Err(TetherError::EasyTier(format!(
                "SHA256 integrity check failed for EasyTier archive (expected {expected}, got {actual})"
            )));
        }
    }

    let (core, cli) =
        extract_easytier_archive(&zip_bytes, dest_dir, cfg!(windows), preserve_locked_exes)?;
    let version = query_binary_version(&core);

    Ok(EasyTierBinaries { core, cli, version })
}

/// Extracts `easytier-core`, `easytier-cli`, and (for Windows archives) runtime sidecar `.dll`/`.sys`
/// files (`Packet.dll`, `wintun.dll`, `WinDivert64.sys`) from an official EasyTier release archive.
pub fn extract_easytier_archive(
    zip_bytes: &[u8],
    dest_dir: &Path,
    is_windows: bool,
    preserve_locked_exes: bool,
) -> Result<(PathBuf, PathBuf)> {
    fs::create_dir_all(dest_dir).map_err(|e| TetherError::file_io(dest_dir, e))?;

    let cursor = std::io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| TetherError::EasyTier(format!("failed to open EasyTier zip: {e}")))?;

    let core_name = if is_windows {
        "easytier-core.exe"
    } else {
        "easytier-core"
    };
    let cli_name = if is_windows {
        "easytier-cli.exe"
    } else {
        "easytier-cli"
    };
    let mut extracted_core = None;
    let mut extracted_cli = None;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| TetherError::EasyTier(format!("zip entry error: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        let file_name = Path::new(entry.name())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if file_name.is_empty() {
            continue;
        }
        let is_core = file_name.eq_ignore_ascii_case(core_name);
        let is_cli = file_name.eq_ignore_ascii_case(cli_name);
        let is_sidecar = is_windows && is_windows_runtime_sidecar(&file_name);

        if is_core || is_cli || is_sidecar {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            let out_path = dest_dir.join(&file_name);
            if let Err(e) = fs::write(&out_path, &buf) {
                if preserve_locked_exes && (is_core || is_cli) && out_path.is_file() {
                    // Existing binary may be locked by a running daemon during sidecar backfill.
                } else {
                    return Err(TetherError::file_io(&out_path, e));
                }
            }
            #[cfg(unix)]
            if !is_windows && (is_core || is_cli) {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&out_path, fs::Permissions::from_mode(0o755))
                    .map_err(|e| TetherError::file_io(&out_path, e))?;
            }
            if is_core {
                extracted_core = Some(out_path);
            } else if is_cli {
                extracted_cli = Some(out_path);
            }
        }
    }

    let core = extracted_core
        .ok_or_else(|| TetherError::EasyTier("archive did not contain easytier-core".into()))?;
    let cli = extracted_cli
        .ok_or_else(|| TetherError::EasyTier("archive did not contain easytier-cli".into()))?;
    Ok((core, cli))
}

pub fn pid_file_path(cfg: &TetherConfig) -> PathBuf {
    cfg.run_dir().join("easytier.pid")
}

pub fn read_managed_pid(cfg: &TetherConfig) -> Option<u32> {
    let path = pid_file_path(cfg);
    let raw = fs::read_to_string(path).ok()?;
    let pid: u32 = raw.trim().parse().ok()?;
    if process_exists(pid) {
        Some(pid)
    } else {
        None
    }
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn process_exists(pid: u32) -> bool {
    let filter = format!("PID eq {pid}");
    let Ok(out) = hidden_cmd("tasklist")
        .args(["/FI", &filter, "/FO", "CSV", "/NH"])
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    parse_windows_tasklist_has_pid(&String::from_utf8_lossy(&out.stdout), pid)
}

#[cfg(not(any(unix, windows)))]
fn process_exists(_pid: u32) -> bool {
    false
}

/// Parses locale-independent `tasklist /FI "PID eq <pid>" /FO CSV /NH` output to verify PID liveness.
pub fn parse_windows_tasklist_has_pid(csv_output: &str, pid: u32) -> bool {
    let target = pid.to_string();
    for line in csv_output.lines() {
        let mut cols = line.split(',');
        let _image = cols.next();
        if let Some(pid_col) = cols.next() {
            if pid_col.trim().trim_matches('"') == target {
                return true;
            }
        }
    }
    false
}

/// Writes `easytier.toml` (guarded by `validate_isolation`) and starts the isolated `easytier-core`
/// background process. If `no_tun` is true, runs in userspace without creating a TUN interface.
pub async fn start_mesh_daemon(cfg: &TetherConfig, no_tun: bool) -> Result<u32> {
    cfg.validate_isolation()?;
    let bins = ensure_binaries(cfg).await?;

    // Stop any previously managed TetherDesk process (never touches system production EasyTier!)
    let _ = stop_mesh_daemon(cfg);

    let et_toml = cfg.render_easytier_toml()?;
    let et_path = cfg.easytier_config_path();
    crate::config::atomic_write_private(&et_path, et_toml.as_bytes())?;

    fs::create_dir_all(cfg.run_dir()).map_err(|e| TetherError::file_io(cfg.run_dir(), e))?;
    fs::create_dir_all(cfg.log_dir()).map_err(|e| TetherError::file_io(cfg.log_dir(), e))?;

    let log_path = cfg.log_dir().join("easytier.log");
    let log_file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| TetherError::file_io(&log_path, e))?;
    let err_file = log_file
        .try_clone()
        .map_err(|e| TetherError::file_io(&log_path, e))?;

    let mut cmd = hidden_cmd(&bins.core);
    #[cfg(windows)]
    if et_path.is_absolute() {
        if let Some(core_dir) = bins.core.parent() {
            cmd.current_dir(core_dir);
        }
    }
    cmd.arg("-c")
        .arg(&et_path)
        .arg("--rpc-portal")
        .arg(cfg.rpc_portal());
    if no_tun {
        cmd.arg("--no-tun");
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(err_file));

    let child = cmd.spawn().map_err(|e| {
        TetherError::EasyTier(format!("failed to spawn `{}`: {e}", bins.core.display()))
    })?;
    let pid = child.id();
    fs::write(pid_file_path(cfg), pid.to_string())
        .map_err(|e| TetherError::file_io(pid_file_path(cfg), e))?;

    // Wait briefly for the isolated RPC portal to come online.
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if query_node_status_async(cfg).await.running {
            return Ok(pid);
        }
        if !process_exists(pid) {
            let tail = read_log_tail(&log_path, 20);
            let missing_dlls = missing_windows_runtime_files(cfg);
            let dll_hint = if missing_dlls.is_empty() {
                String::new()
            } else {
                format!(
                    " Missing Windows runtime file(s) in {}: {} (run Kernel Upgrade or re-run installer).",
                    cfg.bin_dir().display(),
                    missing_dlls.join(", ")
                )
            };
            return Err(TetherError::EasyTier(format!(
                "easytier-core exited early (check permissions if TUN mode needs root, or pass `--no-tun` / `--no-service`).{dll_hint} Log:\n{tail}"
            )));
        }
    }

    Ok(pid)
}

/// Restarts the isolated mesh daemon if it is currently running, preserving `--no-tun` mode.
/// Returns `Ok(Some(new_pid))` if reloaded, or `Ok(None)` if no daemon was running.
pub async fn reload_mesh_daemon_if_running(cfg: &TetherConfig) -> Result<Option<u32>> {
    cfg.validate_isolation()?;
    let status = query_node_status_async(cfg).await;
    if !status.running {
        return Ok(None);
    }
    let preserve_no_tun = status.no_tun || cfg.network.as_ref().map(|n| n.no_tun).unwrap_or(false);
    let pid = start_mesh_daemon(cfg, preserve_no_tun).await?;
    let _ = restore_saved_forwards(cfg).await;
    Ok(Some(pid))
}

/// After joining a mesh, briefly observes peer gossip for IPv4 collisions. If another remote peer
/// already owns our configured `fixed_ip`, deterministically allocates a free IP in the subnet
/// (skipping all observed peer IPs), saves config, and restarts the isolated daemon.
/// Returns `Ok(Some(new_ip))` if reassigned, or `Ok(None)` if no collision was detected.
pub async fn reconcile_ip_collision(
    cfg: &mut TetherConfig,
    no_tun: bool,
) -> Result<Option<String>> {
    cfg.validate_isolation()?;
    let Some(net) = cfg.network.as_ref() else {
        return Ok(None);
    };
    let Some(my_ip_str) = net.fixed_ip.clone() else {
        return Ok(None);
    };
    let subnet = net.subnet.clone();

    // Give EasyTier a short window (up to ~2.4s) to discover peers on the rendezvous server.
    let mut remote_ips: Vec<Ipv4Addr> = Vec::new();
    let mut collision = false;
    for _ in 0..6 {
        tokio::time::sleep(Duration::from_millis(400)).await;
        if let Ok(peers) = query_peers_async(cfg).await {
            let remotes: Vec<_> = peers
                .into_iter()
                .filter(|p| !p.is_local && !p.is_public_server && !p.ipv4.is_empty())
                .collect();
            if !remotes.is_empty() {
                remote_ips = remotes
                    .iter()
                    .filter_map(|p| p.ipv4.parse::<Ipv4Addr>().ok())
                    .collect();
                collision = remotes.iter().any(|p| p.ipv4 == my_ip_str);
                break;
            }
        }
    }

    if !collision {
        return Ok(None);
    }

    if let Ok(my_ip) = my_ip_str.parse::<Ipv4Addr>() {
        if !remote_ips.contains(&my_ip) {
            remote_ips.push(my_ip);
        }
    }
    let device_id = cfg.stable_device_id();
    let new_ip =
        deterministic_member_ip_with_seed(&subnet, &cfg.hostname, &device_id, &remote_ips)?
            .to_string();

    if let Some(net_mut) = cfg.network.as_mut() {
        net_mut.fixed_ip = Some(new_ip.clone());
    }
    cfg.validate_isolation()?;
    cfg.save()?;
    start_mesh_daemon(cfg, no_tun).await?;
    Ok(Some(new_ip))
}

/// Stops ONLY the TetherDesk-managed PID recorded in `~/.tetherdesk/run/easytier.pid`.
pub fn stop_mesh_daemon(cfg: &TetherConfig) -> Result<bool> {
    cfg.validate_isolation()?;
    let pid_path = pid_file_path(cfg);
    let Some(pid) = read_managed_pid(cfg) else {
        let _ = fs::remove_file(&pid_path);
        return Ok(false);
    };

    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
        for _ in 0..10 {
            if !process_exists(pid) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if process_exists(pid) {
            let _ = Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .status();
        }
    }
    #[cfg(not(unix))]
    {
        let _ = hidden_cmd("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .status();
    }
    let _ = fs::remove_file(&pid_path);
    Ok(true)
}

fn read_log_tail(path: &Path, lines: usize) -> String {
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let all: Vec<&str> = content.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}

/// Queries live peer list from the configured EasyTier instance's RPC portal (`-o json`).
pub fn query_peers(cfg: &TetherConfig) -> Result<Vec<MeshPeerInfo>> {
    cfg.validate_isolation()?;
    let bins = find_binaries(cfg).ok_or_else(|| {
        TetherError::EasyTier("easytier-cli not found; run `tether init` or `tether join`".into())
    })?;
    query_peers_at_rpc(&bins.cli, &cfg.rpc_portal())
}

pub fn query_peers_at_rpc(cli_bin: &Path, rpc_portal: &str) -> Result<Vec<MeshPeerInfo>> {
    let out = hidden_cmd(cli_bin)
        .args(["-p", rpc_portal, "-o", "json", "peer"])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to execute easytier-cli: {e}")))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(TetherError::EasyTier(format!(
            "easytier-cli peer query failed on {rpc_portal}: {stderr}"
        )));
    }

    parse_easytier_peers_json(&String::from_utf8_lossy(&out.stdout))
}

pub fn parse_easytier_peers_json(raw: &str) -> Result<Vec<MeshPeerInfo>> {
    let arr: Vec<serde_json::Value> = serde_json::from_str(raw)?;
    let mut peers = Vec::with_capacity(arr.len());

    for item in arr {
        let hostname = item
            .get("hostname")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let ipv4 = item
            .get("ipv4")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let cidr = item
            .get("cidr")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let cost = item
            .get("cost")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let lat_ms = item
            .get("lat_ms")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let loss_rate = item
            .get("loss_rate")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let tunnel_proto = item
            .get("tunnel_proto")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let nat_type = item
            .get("nat_type")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();
        let version = item
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("-")
            .to_string();

        let is_local = cost.eq_ignore_ascii_case("local");
        let is_public_server = ipv4.is_empty() || hostname.starts_with("PublicServer_");

        peers.push(MeshPeerInfo {
            hostname,
            ipv4,
            cidr,
            cost,
            lat_ms,
            loss_rate,
            tunnel_proto,
            nat_type,
            version,
            is_local,
            is_public_server,
        });
    }

    Ok(peers)
}

/// Queries local node status from the configured EasyTier RPC portal (non-throwing, returns `running: false` if offline).
pub fn query_node_status(cfg: &TetherConfig) -> LocalNodeStatus {
    let rpc = cfg.rpc_portal();
    let pid = read_managed_pid(cfg);
    let Some(bins) = find_binaries(cfg) else {
        return LocalNodeStatus {
            running: false,
            rpc_portal: rpc,
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid,
            no_tun: false,
        };
    };

    let Ok(out) = hidden_cmd(&bins.cli)
        .args(["-p", &rpc, "-o", "json", "node"])
        .output()
    else {
        return LocalNodeStatus {
            running: false,
            rpc_portal: rpc,
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid,
            no_tun: false,
        };
    };

    if !out.status.success() {
        return LocalNodeStatus {
            running: false,
            rpc_portal: rpc,
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid,
            no_tun: false,
        };
    }

    let val: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
    let peers = query_peers_at_rpc(&bins.cli, &rpc).unwrap_or_default();
    let mesh_peers = peers
        .iter()
        .filter(|p| !p.is_public_server && !p.is_local)
        .count();
    let no_tun = val
        .get("config")
        .and_then(|v| v.as_str())
        .map(|s| s.contains("no_tun = true"))
        .unwrap_or(false);

    LocalNodeStatus {
        running: true,
        rpc_portal: rpc,
        ipv4_addr: val
            .get("ipv4_addr")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from),
        hostname: val
            .get("hostname")
            .and_then(|v| v.as_str())
            .map(String::from),
        version: val
            .get("version")
            .and_then(|v| v.as_str())
            .map(String::from),
        peer_count: mesh_peers,
        pid,
        no_tun,
    }
}

/// Lists active EasyTier dynamic port-forward rules from the configured RPC portal.
pub fn list_port_forwards(cfg: &TetherConfig) -> Result<Vec<PortForwardEntry>> {
    cfg.validate_isolation()?;
    let bins =
        find_binaries(cfg).ok_or_else(|| TetherError::EasyTier("easytier-cli not found".into()))?;
    let out = hidden_cmd(&bins.cli)
        .args([
            "-p",
            &cfg.rpc_portal(),
            "-o",
            "json",
            "port-forward",
            "list",
        ])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to query port-forwards: {e}")))?;
    if !out.status.success() {
        return Ok(Vec::new());
    }
    Ok(parse_port_forward_json(&String::from_utf8_lossy(
        &out.stdout,
    )))
}

/// Async non-blocking wrapper around `query_node_status`.
pub async fn query_node_status_async(cfg: &TetherConfig) -> LocalNodeStatus {
    let cfg_owned = cfg.clone();
    tokio::task::spawn_blocking(move || query_node_status(&cfg_owned))
        .await
        .unwrap_or_else(|_| LocalNodeStatus {
            running: false,
            rpc_portal: cfg.rpc_portal(),
            ipv4_addr: None,
            hostname: None,
            version: None,
            peer_count: 0,
            pid: None,
            no_tun: false,
        })
}

/// Async non-blocking wrapper around `query_peers`.
pub async fn query_peers_async(cfg: &TetherConfig) -> Result<Vec<MeshPeerInfo>> {
    let cfg_owned = cfg.clone();
    tokio::task::spawn_blocking(move || query_peers(&cfg_owned))
        .await
        .map_err(|e| TetherError::EasyTier(format!("peer query task panicked: {e}")))?
}

/// Async non-blocking wrapper around `list_port_forwards`.
pub async fn list_port_forwards_async(cfg: &TetherConfig) -> Result<Vec<PortForwardEntry>> {
    let cfg_owned = cfg.clone();
    tokio::task::spawn_blocking(move || list_port_forwards(&cfg_owned))
        .await
        .map_err(|e| TetherError::EasyTier(format!("port-forward list task panicked: {e}")))?
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichedMeshDevice {
    pub hostname: String,
    pub ssh_alias: String,
    pub ipv4: String,
    pub rustdesk_target: String,
    pub ssh_host: String,
    pub ssh_port: Option<u16>,
    pub link: String,
    pub is_p2p: bool,
    pub rtt_ms: String,
    pub loss_rate: String,
    pub nat_type: String,
    pub rustdesk_21118: bool,
    pub ssh_22: bool,
    pub is_local: bool,
}

/// Queries live mesh peers and probes RustDesk (21118) + SSH (22) reachability for ALL devices
/// **concurrently** without blocking the Tokio runtime. In `--no-tun` mode, fetches the existing
/// port-forward table once instead of `2 * N` times.
pub async fn inspect_mesh_devices(
    cfg: &TetherConfig,
    node: &LocalNodeStatus,
    probe_timeout: Duration,
) -> Result<Vec<EnrichedMeshDevice>> {
    let raw_peers = query_peers_async(cfg).await?;
    let mesh_nodes: Vec<MeshPeerInfo> = raw_peers
        .into_iter()
        .filter(|p| !p.is_public_server)
        .collect();

    if mesh_nodes.is_empty() {
        return Ok(Vec::new());
    }

    // In `--no-tun` mode, fetch existing port-forwards ONCE and ensure any missing rules before probing.
    let existing_forwards = if node.no_tun {
        list_port_forwards_async(cfg).await.unwrap_or_default()
    } else {
        Vec::new()
    };

    struct PreparedProbeTarget {
        idx: usize,
        peer: MeshPeerInfo,
        rd_fwd: Option<(String, u16)>,
        ssh_fwd: Option<(String, u16)>,
    }

    let prepared: Vec<PreparedProbeTarget> = if node.no_tun {
        let cfg_clone = cfg.clone();
        let nodes_clone = mesh_nodes.clone();
        tokio::task::spawn_blocking(move || {
            let mut cache = existing_forwards;
            let mut out = Vec::with_capacity(nodes_clone.len());
            for (idx, peer) in nodes_clone.into_iter().enumerate() {
                if peer.ipv4.is_empty() || peer.is_local {
                    out.push(PreparedProbeTarget {
                        idx,
                        peer,
                        rd_fwd: None,
                        ssh_fwd: None,
                    });
                } else {
                    let rd_fwd = ensure_port_forward_cached(
                        &cfg_clone,
                        &peer.ipv4,
                        RUSTDESK_DIRECT_PORT,
                        &mut cache,
                    )
                    .ok();
                    let ssh_fwd =
                        ensure_port_forward_cached(&cfg_clone, &peer.ipv4, 22, &mut cache).ok();
                    out.push(PreparedProbeTarget {
                        idx,
                        peer,
                        rd_fwd,
                        ssh_fwd,
                    });
                }
            }
            out
        })
        .await
        .map_err(|e| TetherError::EasyTier(format!("port-forward setup task panicked: {e}")))?
    } else {
        mesh_nodes
            .into_iter()
            .enumerate()
            .map(|(idx, peer)| PreparedProbeTarget {
                idx,
                peer,
                rd_fwd: None,
                ssh_fwd: None,
            })
            .collect()
    };

    let mut set = tokio::task::JoinSet::new();
    let no_tun = node.no_tun;
    for PreparedProbeTarget {
        idx,
        peer: p,
        rd_fwd,
        ssh_fwd,
    } in prepared
    {
        set.spawn(async move {
            let (rd_ok, ssh_ok, rd_target, ssh_host, ssh_port) = if p.ipv4.is_empty() {
                (false, false, String::new(), String::new(), None)
            } else if p.is_local {
                let (r, s) = tokio::join!(
                    rustdesk::probe_tcp_port("127.0.0.1", RUSTDESK_DIRECT_PORT, probe_timeout),
                    rustdesk::probe_tcp_port("127.0.0.1", 22, probe_timeout),
                );
                (r, s, p.ipv4.clone(), p.ipv4.clone(), None)
            } else if no_tun {
                let rd_port = rd_fwd.as_ref().map(|(_, lp)| *lp);
                let sp = ssh_fwd.as_ref().map(|(_, lp)| *lp);
                let (rd_ok, ssh_ok) = tokio::join!(
                    async {
                        match rd_port {
                            Some(lp) => {
                                rustdesk::probe_tcp_banner("127.0.0.1", lp, probe_timeout).await
                            }
                            None => false,
                        }
                    },
                    async {
                        match sp {
                            Some(lp) => {
                                rustdesk::probe_tcp_banner("127.0.0.1", lp, probe_timeout).await
                            }
                            None => false,
                        }
                    }
                );
                let rd_t = rd_fwd
                    .as_ref()
                    .map(|(bind, _)| bind.clone())
                    .unwrap_or_else(|| p.ipv4.clone());
                let (sh, sp_out) = match sp {
                    Some(lp) => ("127.0.0.1".to_string(), Some(lp)),
                    None => (p.ipv4.clone(), None),
                };
                (rd_ok, ssh_ok, rd_t, sh, sp_out)
            } else {
                let (r, s) = tokio::join!(
                    rustdesk::probe_tcp_port(&p.ipv4, RUSTDESK_DIRECT_PORT, probe_timeout),
                    rustdesk::probe_tcp_port(&p.ipv4, 22, probe_timeout),
                );
                (r, s, p.ipv4.clone(), p.ipv4.clone(), None)
            };

            let is_p2p = p.cost.eq_ignore_ascii_case("p2p");
            let link = if p.is_local {
                "Local".to_string()
            } else if is_p2p {
                format!("P2P ({})", p.tunnel_proto)
            } else {
                format!("Relay ({})", p.cost)
            };

            (
                idx,
                EnrichedMeshDevice {
                    ssh_alias: ssh::alias_for_host(&p.hostname),
                    hostname: p.hostname,
                    ipv4: p.ipv4,
                    rustdesk_target: rd_target,
                    ssh_host,
                    ssh_port,
                    link,
                    is_p2p,
                    rtt_ms: p.lat_ms,
                    loss_rate: p.loss_rate,
                    nat_type: p.nat_type,
                    rustdesk_21118: rd_ok,
                    ssh_22: ssh_ok,
                    is_local: p.is_local,
                },
            )
        });
    }

    let mut indexed = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(item) = res {
            indexed.push(item);
        }
    }
    indexed.sort_by_key(|(idx, _)| *idx);
    Ok(indexed.into_iter().map(|(_, dev)| dev).collect())
}

pub fn parse_port_forward_json(raw: &str) -> Vec<PortForwardEntry> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(cfgs) = val.get("cfgs").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in cfgs {
        let proto = match item.get("socket_type").or_else(|| item.get("proto")) {
            Some(v) if v.as_u64() == Some(0) => "tcp".to_string(),
            Some(v) if v.as_u64() == Some(1) => "udp".to_string(),
            Some(v) => v.as_str().unwrap_or("tcp").to_ascii_lowercase(),
            None => "tcp".to_string(),
        };
        let bind_addr = extract_addr_field(item.get("bind_addr"));
        let dst_addr = extract_addr_field(item.get("dst_addr"));
        if let (Some(b), Some(d)) = (bind_addr, dst_addr) {
            out.push(PortForwardEntry {
                proto,
                bind_addr: b,
                dst_addr: d,
            });
        }
    }
    out
}

fn extract_addr_field(val: Option<&serde_json::Value>) -> Option<String> {
    let v = val?;
    if let Some(s) = v.as_str() {
        return Some(s.to_string());
    }
    // EasyTier v2.6.4 encodes SocketAddr as {"port": 21299, "ip": {"Ipv4": {"addr": 2130706433}}}
    let port = v.get("port").and_then(|p| p.as_u64())?;
    if let Some(v4_num) = v
        .pointer("/ip/Ipv4/addr")
        .or_else(|| v.pointer("/addr/v4/addr"))
        .or_else(|| v.pointer("/v4/addr"))
        .and_then(|a| a.as_u64())
    {
        let ip = std::net::Ipv4Addr::from(v4_num as u32);
        return Some(format!("{ip}:{port}"));
    }
    None
}

/// Computes a deterministic preferred local loopback port for a remote mesh IP & service port,
/// e.g. `10.127.x.2:21118` -> `21202`, `10.127.x.2:22` -> `22102`.
pub fn preferred_forward_port(remote_ip: &str, remote_port: u16) -> u16 {
    let last_octet: u16 = remote_ip
        .parse::<std::net::Ipv4Addr>()
        .map(|ip| u16::from(ip.octets()[3]))
        .unwrap_or(10);
    match remote_port {
        21118 => 21200u16.saturating_add(last_octet),
        22 => 22100u16.saturating_add(last_octet),
        other => 23000u16.saturating_add((other % 1000).saturating_add(last_octet)),
    }
}

/// Idempotently ensures a local TCP loopback forward (`127.0.0.1:<local_port> -> <remote_ip>:<remote_port>`)
/// on the running EasyTier instance. Enables zero-sudo, zero-FlClash-conflict RustDesk & SSH even in `--no-tun` Mesh mode!
pub fn ensure_port_forward(
    cfg: &TetherConfig,
    remote_ip: &str,
    remote_port: u16,
) -> Result<(String, u16)> {
    let mut existing = list_port_forwards(cfg).unwrap_or_default();
    ensure_port_forward_cached(cfg, remote_ip, remote_port, &mut existing)
}

fn ensure_port_forward_cached(
    cfg: &TetherConfig,
    remote_ip: &str,
    remote_port: u16,
    existing: &mut Vec<PortForwardEntry>,
) -> Result<(String, u16)> {
    cfg.validate_isolation()?;
    let target = format!("{remote_ip}:{remote_port}");

    if let Some(hit) = existing
        .iter()
        .find(|e| e.dst_addr == target && e.bind_addr.starts_with("127.0.0.1:"))
    {
        if let Some(p) = hit
            .bind_addr
            .rsplit(':')
            .next()
            .and_then(|s| s.parse::<u16>().ok())
        {
            return Ok((hit.bind_addr.clone(), p));
        }
    }

    let bins =
        find_binaries(cfg).ok_or_else(|| TetherError::EasyTier("easytier-cli not found".into()))?;
    let preferred = preferred_forward_port(remote_ip, remote_port);
    let local_port = pick_free_local_port(preferred);
    let bind = format!("127.0.0.1:{local_port}");

    let out = hidden_cmd(&bins.cli)
        .args([
            "-p",
            &cfg.rpc_portal(),
            "port-forward",
            "add",
            "tcp",
            &bind,
            &target,
        ])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to add port-forward: {e}")))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(TetherError::EasyTier(format!(
            "easytier-cli port-forward add {bind} -> {target} failed: {stderr}"
        )));
    }

    existing.push(PortForwardEntry {
        proto: "tcp".to_string(),
        bind_addr: bind.clone(),
        dst_addr: target,
    });

    Ok((bind, local_port))
}

/// Adds a user-defined TCP loopback port forward (`127.0.0.1:<local_port> -> <remote_ip>:<remote_port>`).
/// If `preferred_local_port` is `None`, automatically picks a free deterministic local port.
pub fn add_custom_port_forward(
    cfg: &TetherConfig,
    remote_ip: &str,
    remote_port: u16,
    preferred_local_port: Option<u16>,
) -> Result<(String, u16)> {
    cfg.validate_isolation()?;
    let target = format!("{remote_ip}:{remote_port}");

    if let Ok(existing) = list_port_forwards(cfg) {
        if let Some(hit) = existing.into_iter().find(|e| {
            e.dst_addr == target
                && e.bind_addr.starts_with("127.0.0.1:")
                && preferred_local_port
                    .map(|p| e.bind_addr.ends_with(&format!(":{p}")))
                    .unwrap_or(true)
        }) {
            if let Some(p) = hit
                .bind_addr
                .rsplit(':')
                .next()
                .and_then(|s| s.parse::<u16>().ok())
            {
                return Ok((hit.bind_addr, p));
            }
        }
    }

    let bins =
        find_binaries(cfg).ok_or_else(|| TetherError::EasyTier("easytier-cli not found".into()))?;
    let wanted =
        preferred_local_port.unwrap_or_else(|| preferred_forward_port(remote_ip, remote_port));
    let local_port = pick_free_local_port(wanted);
    let bind = format!("127.0.0.1:{local_port}");

    let out = hidden_cmd(&bins.cli)
        .args([
            "-p",
            &cfg.rpc_portal(),
            "port-forward",
            "add",
            "tcp",
            &bind,
            &target,
        ])
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to add custom port-forward: {e}")))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(TetherError::EasyTier(format!(
            "easytier-cli port-forward add {bind} -> {target} failed: {stderr}"
        )));
    }

    Ok((bind, local_port))
}

/// Removes an active TCP/UDP port forward rule from the running EasyTier RPC portal.
pub fn remove_port_forward(
    cfg: &TetherConfig,
    proto: &str,
    bind_addr: &str,
    dst_addr: Option<&str>,
) -> Result<()> {
    cfg.validate_isolation()?;
    let bins =
        find_binaries(cfg).ok_or_else(|| TetherError::EasyTier("easytier-cli not found".into()))?;
    let mut args = vec![
        "-p".to_string(),
        cfg.rpc_portal(),
        "port-forward".to_string(),
        "remove".to_string(),
        proto.to_string(),
        bind_addr.to_string(),
    ];
    if let Some(dst) = dst_addr {
        if !dst.is_empty() {
            args.push(dst.to_string());
        }
    }
    let out = hidden_cmd(&bins.cli)
        .args(&args)
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to remove port-forward: {e}")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(TetherError::EasyTier(format!(
            "easytier-cli port-forward remove {bind_addr} failed: {stderr}"
        )));
    }
    Ok(())
}

/// Restores all persisted `custom_forwards` rules on the running EasyTier instance.
pub async fn restore_saved_forwards(cfg: &TetherConfig) -> usize {
    let rules = cfg
        .network
        .as_ref()
        .map(|n| n.custom_forwards.clone())
        .unwrap_or_default();
    if rules.is_empty() {
        return 0;
    }
    let cfg_owned = cfg.clone();
    tokio::task::spawn_blocking(move || {
        let mut restored = 0usize;
        for r in rules {
            if add_custom_port_forward(&cfg_owned, &r.remote_ip, r.remote_port, Some(r.local_port))
                .is_ok()
            {
                restored += 1;
            }
        }
        restored
    })
    .await
    .unwrap_or(0)
}

/// Reads the trailing `max_lines` of `~/.tetherdesk/logs/easytier.log`.
pub fn read_kernel_log_tail(cfg: &TetherConfig, max_lines: usize) -> String {
    let log_path = cfg.log_dir().join("easytier.log");
    read_log_tail(&log_path, max_lines.clamp(10, 500))
}

/// Downloads the latest official EasyTier release into `~/.tetherdesk/bin/` (with SHA256 check)
/// and reloads the isolated mesh daemon if it is currently running.
pub async fn upgrade_official_binaries(
    cfg: &TetherConfig,
) -> Result<(EasyTierBinaries, Option<u32>)> {
    cfg.validate_isolation()?;
    let was_running = query_node_status_async(cfg).await;
    if was_running.running {
        let _ = stop_mesh_daemon(cfg);
    }
    let bins = download_official_binaries(&cfg.bin_dir()).await?;
    let reloaded_pid = if was_running.running {
        let preserve_no_tun =
            was_running.no_tun || cfg.network.as_ref().map(|n| n.no_tun).unwrap_or(false);
        let pid = start_mesh_daemon(cfg, preserve_no_tun).await?;
        let _ = restore_saved_forwards(cfg).await;
        Some(pid)
    } else {
        None
    };
    Ok((bins, reloaded_pid))
}

/// Configuration for an ephemeral zero-TUN (`--no-tun` + `--port-forward`) Assist tunnel.
#[derive(Debug, Clone)]
pub struct AssistTunnelSpec {
    pub network_name: String,
    pub network_secret: String,
    pub peers: Vec<String>,
    pub is_helper: bool,
    pub local_forward_port: u16,
    pub target_rustdesk_port: u16,
    pub rpc_port: u16,
}

/// RAII guard for an ephemeral `--no-tun` Assist process. Automatically terminates the tunnel on Drop.
pub struct AssistSessionGuard {
    child: Option<Child>,
    pub rpc_portal: String,
    pub local_bind: Option<String>,
    pub cli_bin: PathBuf,
}

impl AssistSessionGuard {
    pub async fn spawn(cfg: &TetherConfig, spec: &AssistTunnelSpec) -> Result<Self> {
        if spec.rpc_port == PROTECTED_RPC_PORT {
            return Err(TetherError::IsolationViolation(
                "assist rpc_port cannot collide with protected 15888".into(),
            ));
        }
        let bins = ensure_binaries(cfg).await?;
        let rpc_portal = format!("127.0.0.1:{}", spec.rpc_port);
        let instance_name = format!("tether-assist-{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let vip = if spec.is_helper {
            format!("{ASSIST_HELPER_IP}/24")
        } else {
            format!("{ASSIST_TARGET_IP}/24")
        };

        let mut cmd = hidden_cmd(&bins.core);
        #[cfg(windows)]
        if let Some(core_dir) = bins.core.parent() {
            cmd.current_dir(core_dir);
        }
        cmd.args([
            "--no-tun",
            "--latency-first",
            "--enable-kcp-proxy",
            "--instance-name",
            &instance_name,
            "--rpc-portal",
            &rpc_portal,
            "--ipv4",
            &vip,
            "--network-name",
            &spec.network_name,
            "--network-secret",
            &spec.network_secret,
            "--listeners",
            "tcp://0.0.0.0:0",
            "udp://0.0.0.0:0",
            "--relay-network-whitelist",
            "",
        ]);

        for peer in &spec.peers {
            cmd.arg("-p").arg(peer);
        }

        let local_bind = if spec.is_helper {
            let bind = format!("127.0.0.1:{}", spec.local_forward_port);
            let fwd = format!(
                "tcp://{bind}/{ASSIST_TARGET_IP}:{}",
                spec.target_rustdesk_port
            );
            cmd.arg("--port-forward").arg(fwd);
            Some(bind)
        } else {
            // Expose localhost:21118 on the target so the helper's port-forward reaches RustDesk
            // even under `--no-tun` (smoltcp userspace proxy maps target VIP -> localhost).
            None
        };

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child = cmd.spawn().map_err(|e| {
            TetherError::EasyTier(format!("failed to spawn assist easytier-core: {e}"))
        })?;

        // Wait briefly for assist RPC portal readiness
        let guard = Self {
            child: Some(child),
            rpc_portal: rpc_portal.clone(),
            local_bind,
            cli_bin: bins.cli,
        };

        for _ in 0..16 {
            tokio::time::sleep(Duration::from_millis(250)).await;
            if query_peers_at_rpc(&guard.cli_bin, &guard.rpc_portal).is_ok() {
                break;
            }
        }

        Ok(guard)
    }

    pub fn peers(&self) -> Result<Vec<MeshPeerInfo>> {
        query_peers_at_rpc(&self.cli_bin, &self.rpc_portal)
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for AssistSessionGuard {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Picks an unused local TCP port starting at `preferred` (fallback ephemeral).
pub fn pick_free_local_port(preferred: u16) -> u16 {
    if std::net::TcpListener::bind(("127.0.0.1", preferred)).is_ok() {
        return preferred;
    }
    std::net::TcpListener::bind(("127.0.0.1", 0))
        .and_then(|l| l.local_addr())
        .map(|a| a.port())
        .unwrap_or(preferred.saturating_add(1))
}

// ---------------------------------------------------------------------------
// Isolated Windows system service ("background mesh") management.
//
// Uses the official `easytier-cli service` subcommand (available in the
// bundled EasyTier 2.6.4) with a custom service name so it never collides with
// a production EasyTier installation. EasyTier's service manager runs
// easytier-core as SYSTEM with delayed auto-start, so the mesh is available
// before any user logs in (unattended background networking).
// ---------------------------------------------------------------------------

/// Isolated service name — deliberately different from production EasyTier
/// (`easytier`, `com.easytier.core`) to honour the isolation guard.
pub const TETHER_SERVICE_NAME: &str = "com.tetherdesk.core";
pub const TETHER_SERVICE_DISPLAY: &str = "TetherDesk Background Mesh";

/// Runs `easytier-cli service <sub> --name com.tetherdesk.core ...` directly.
/// Requires administrator privileges; callers should go through the elevated
/// wrappers below when running from the (non-elevated) desktop app.
#[cfg(windows)]
fn run_service_cli_direct(cli: &Path, args: &[String]) -> Result<String> {
    let out = hidden_cmd(cli)
        .args(args)
        .output()
        .map_err(|e| TetherError::EasyTier(format!("failed to run easytier-cli service: {e}")))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !out.status.success() {
        return Err(TetherError::EasyTier(format!(
            "easytier-cli service failed: {} {}",
            stdout, stderr
        )));
    }
    Ok(if stderr.is_empty() { stdout } else { format!("{stdout} {stderr}").trim().to_string() })
}

/// Windows-only check: is the current process running elevated (admin)?
#[cfg(windows)]
fn is_running_as_admin() -> bool {
    let out = hidden_cmd("net").args(["session"]).output();
    // `net session` succeeds only in an elevated shell.
    matches!(out, Ok(o) if o.status.success())
}

/// PowerShell literal-quote helper: wraps a path in single quotes and doubles
/// any embedded single quote, safe inside a `-Command` / script string.
#[cfg(windows)]
fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Executes a PowerShell script file elevated via UAC and waits for it to
/// finish. `-Wait` keeps the elevated window until the script completes so we
/// can report success deterministically. Taking a file path (instead of inline
/// command text) avoids fragile quoting through `Start-Process -ArgumentList`.
#[cfg(windows)]
fn run_elevated_script(script_path: &Path) -> Result<()> {
    // -ArgumentList is a PowerShell array; wrap the (possibly space-containing)
    // script path in double quotes as one element, then single-quote that
    // element for the outer -Command string.
    let path_with_dq = format!("\"{}\"", script_path.to_string_lossy());
    let ps_cmd = format!(
        "Start-Process powershell -Verb RunAs -Wait -ArgumentList '-NoProfile','-File',{}",
        ps_quote(&path_with_dq)
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
        .status()
        .map_err(|e| TetherError::EasyTier(format!("failed to launch elevated PowerShell: {e}")))?;
    if !status.success() {
        return Err(TetherError::EasyTier(
            "elevation was cancelled or failed (administrator rights are required to install the system service)".into(),
        ));
    }
    Ok(())
}

/// Status of the isolated background mesh service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshServiceStatus {
    pub installed: bool,
    pub running: bool,
    pub detail: String,
}

/// Installs (or updates) and starts the isolated background mesh service.
///
/// Writes the active network config, then registers `com.tetherdesk.core` via
/// `easytier-cli service install` with the isolated easytier.toml and RPC
/// portal. If the desktop app is not elevated, the privileged CLI call is
/// relaunched through a UAC prompt.
#[cfg(windows)]
pub async fn install_mesh_service(cfg: &TetherConfig, network_name: &str) -> Result<MeshServiceStatus> {
    let mut cfg = cfg.clone();
    cfg.switch_profile(network_name)?;
    cfg.save()?;

    // Render + persist the isolated easytier.toml the service will load.
    let et_toml = cfg.render_easytier_toml()?;
    let et_path = cfg.easytier_config_path();
    crate::config::atomic_write_private(&et_path, et_toml.as_bytes())?;

    // Ensure binaries are present before we reference their absolute paths.
    let bins = ensure_binaries(&cfg).await?;
    let cli = canonicalize_or_self(&bins.cli)?;
    let core = canonicalize_or_self(&bins.core)?;

    // Stop any user-mode daemon so the service owns the TUN/RPC endpoints.
    let _ = stop_mesh_daemon(&cfg);

    let rpc = cfg.rpc_portal();
    // Raw argv passed straight to easytier-cli (no shell quoting here).
    let install_args: Vec<String> = vec![
        "service".into(),
        "--name".into(),
        TETHER_SERVICE_NAME.into(),
        "install".into(),
        "--display-name".into(),
        TETHER_SERVICE_DISPLAY.into(),
        "--description".into(),
        "TetherDesk isolated encrypted P2P mesh (background)".into(),
        "--service-work-dir".into(),
        core.parent().unwrap_or(Path::new("C:\\")).to_string_lossy().into_owned(),
        "--core-path".into(),
        core.to_string_lossy().into_owned(),
        "--core-args".into(),
        "-c".into(),
        et_path.to_string_lossy().into_owned(),
        "--rpc-portal".into(),
        rpc.clone(),
    ];
    let start_args: Vec<String> = vec![
        "service".into(), "--name".into(), TETHER_SERVICE_NAME.into(), "start".into(),
    ];

    if is_running_as_admin() {
        run_service_cli_direct(&cli, &install_args)?;
        let start_out = run_service_cli_direct(&cli, &start_args)?;
        return Ok(mesh_service_status_inner(&cli, &start_out));
    }

    // Elevate: build one PowerShell script that runs install + start and
    // writes the outcome to a result file we poll below. Quote each argv token.
    let result_path = cfg.run_dir().join("service_install.result");
    let _ = fs::remove_file(&result_path);
    let script_path = cfg.run_dir().join("install_background_service.ps1");
    fs::create_dir_all(cfg.run_dir())?;
    let cli_s = ps_quote(&cli.to_string_lossy());
    let install_line = format!("{cli_s} {}", ps_args(&install_args));
    let start_line = format!("{cli_s} {}", ps_args(&start_args));
    let script = format!(
        "$ErrorActionPreference='Stop'\n\
         try {{\n\
           & {install_line} | Out-Null\n\
           & {start_line} | Out-Null\n\
           $msg = 'OK'\n\
         }} catch {{ $msg = 'ERR: ' + $_.Exception.Message }}\n\
         Set-Content -Path {result} -Value $msg\n",
        install_line = install_line,
        start_line = start_line,
        result = ps_quote(&result_path.to_string_lossy()),
    );
    fs::write(&script_path, script)?;

    run_elevated_script(&script_path)?;

    // Wait up to ~30s for the elevated script to write its result file.
    let mut outcome: Option<String> = None;
    for _ in 0..60 {
        if let Ok(s) = fs::read_to_string(&result_path) {
            outcome = Some(s.trim().to_string());
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    match outcome {
        Some(s) if s == "OK" => Ok(mesh_service_status_inner(&cli, "installed and started")),
        Some(s) => Err(TetherError::EasyTier(format!("background service setup failed: {s}"))),
        None => Err(TetherError::EasyTier(
            "timed out waiting for elevated service installation; check TetherDesk logs".into(),
        )),
    }
}

/// Stops and uninstalls the isolated background mesh service (elevated).
#[cfg(windows)]
pub async fn uninstall_mesh_service(cfg: &TetherConfig) -> Result<MeshServiceStatus> {
    let bins = ensure_binaries(cfg).await?;
    let cli = canonicalize_or_self(&bins.cli)?;

    let stop_args: Vec<String> = vec![
        "service".into(), "--name".into(), TETHER_SERVICE_NAME.into(), "stop".into(),
    ];
    let uninstall_args: Vec<String> = vec![
        "service".into(), "--name".into(), TETHER_SERVICE_NAME.into(), "uninstall".into(),
    ];

    if is_running_as_admin() {
        let _ = run_service_cli_direct(&cli, &stop_args);
        let out = run_service_cli_direct(&cli, &uninstall_args)?;
        return Ok(mesh_service_status_inner(&cli, &out));
    }

    let result_path = cfg.run_dir().join("service_uninstall.result");
    let _ = fs::remove_file(&result_path);
    let script_path = cfg.run_dir().join("uninstall_background_service.ps1");
    fs::create_dir_all(cfg.run_dir())?;
    let cli_s = ps_quote(&cli.to_string_lossy());
    let stop_line = format!("{cli_s} {}", ps_args(&stop_args));
    let uninstall_line = format!("{cli_s} {}", ps_args(&uninstall_args));
    let script = format!(
        "$ErrorActionPreference='Stop'\n\
         try {{\n\
           & {stop_line} | Out-Null\n\
           & {uninstall_line} | Out-Null\n\
           $msg='OK'\n\
         }} catch {{ $msg='ERR: ' + $_.Exception.Message }}\n\
         Set-Content -Path {result} -Value $msg\n",
        stop_line = stop_line,
        uninstall_line = uninstall_line,
        result = ps_quote(&result_path.to_string_lossy()),
    );
    fs::write(&script_path, script)?;
    run_elevated_script(&script_path)?;

    let mut outcome: Option<String> = None;
    for _ in 0..60 {
        if let Ok(s) = fs::read_to_string(&result_path) {
            outcome = Some(s.trim().to_string());
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    match outcome {
        Some(s) if s == "OK" => Ok(mesh_service_status_inner(&cli, "uninstalled")),
        Some(s) => Err(TetherError::EasyTier(format!("background service uninstall failed: {s}"))),
        None => Err(TetherError::EasyTier("timed out waiting for elevated service uninstall".into())),
    }
}

/// Queries whether the isolated background mesh service is installed/running.
#[cfg(windows)]
pub fn mesh_service_status(cfg: &TetherConfig) -> Result<MeshServiceStatus> {
    let bins = find_binaries(cfg)
        .ok_or_else(|| TetherError::EasyTier("easytier-cli not found; run `tether init` first".into()))?;
    Ok(mesh_service_status_inner(&bins.cli, ""))
}

#[cfg(windows)]
fn mesh_service_status_inner(cli: &Path, detail: &str) -> MeshServiceStatus {
    let out = hidden_cmd(cli)
        .arg("service")
        .arg("--name")
        .arg(TETHER_SERVICE_NAME)
        .arg("status")
        .output();
    let text = match out {
        Ok(o) => {
            let s = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            s.trim().to_string()
        }
        Err(e) => e.to_string(),
    };
    let lower = text.to_ascii_lowercase();
    let installed = !lower.contains("not installed") && !lower.contains("does not exist");
    let running = lower.contains("running");
    MeshServiceStatus {
        installed,
        running,
        detail: if detail.is_empty() { text } else { detail.to_string() },
    }
}

/// Non-Windows stub: background system service is a Windows-only feature.
#[cfg(not(windows))]
pub async fn install_mesh_service(_cfg: &TetherConfig, _network_name: &str) -> Result<MeshServiceStatus> {
    Err(TetherError::EasyTier("background system service is only supported on Windows".into()))
}
#[cfg(not(windows))]
pub async fn uninstall_mesh_service(_cfg: &TetherConfig) -> Result<MeshServiceStatus> {
    Err(TetherError::EasyTier("background system service is only supported on Windows".into()))
}
#[cfg(not(windows))]
pub fn mesh_service_status(_cfg: &TetherConfig) -> Result<MeshServiceStatus> {
    Err(TetherError::EasyTier("background system service is only supported on Windows".into()))
}
#[cfg(not(windows))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeshServiceStatus {
    pub installed: bool,
    pub running: bool,
    pub detail: String,
}

#[cfg(windows)]
fn canonicalize_or_self(p: &Path) -> Result<PathBuf> {
    Ok(std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()))
}

/// Joins an argv vector into a PowerShell command tail with each token
/// single-quoted. Used only when building the elevated helper script text.
#[cfg(windows)]
fn ps_args(args: &[String]) -> String {
    args.iter().map(|a| ps_quote(a)).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_easytier_peer_json_format() {
        let sample = r#"[
          {
            "cidr": "10.127.42.1/24",
            "ipv4": "10.127.42.1",
            "hostname": "macbook",
            "cost": "Local",
            "lat_ms": "-",
            "loss_rate": "-",
            "tunnel_proto": "-",
            "nat_type": "PortRestricted",
            "version": "2.6.4-8428a89d"
          },
          {
            "cidr": "10.127.42.2/24",
            "ipv4": "10.127.42.2",
            "hostname": "ubuntu-pc",
            "cost": "p2p",
            "lat_ms": "18.40",
            "loss_rate": "0.0%",
            "tunnel_proto": "udp",
            "nat_type": "PortRestricted",
            "version": "2.6.4-8428a89d"
          },
          {
            "cidr": "",
            "ipv4": "",
            "hostname": "PublicServer_Node1",
            "cost": "p2p",
            "lat_ms": "32.10",
            "loss_rate": "0.0%",
            "tunnel_proto": "tcp",
            "nat_type": "Symmetric",
            "version": "2.4.5"
          }
        ]"#;
        let peers = parse_easytier_peers_json(sample).unwrap();
        assert_eq!(peers.len(), 3);
        assert!(peers[0].is_local);
        assert!(!peers[1].is_local && !peers[1].is_public_server);
        assert_eq!(peers[1].cost, "p2p");
        assert!(peers[2].is_public_server);
    }

    #[test]
    fn default_assist_rpc_never_collides_with_protected() {
        assert_ne!(crate::config::DEFAULT_ASSIST_RPC_PORT, PROTECTED_RPC_PORT);
    }

    #[test]
    fn parses_live_easytier_port_forward_json() {
        let sample = r#"{
          "cfgs": [
            {
              "bind_addr": { "port": 21299, "ip": { "Ipv4": { "addr": 2130706433 } } },
              "dst_addr":  { "port": 21118, "ip": { "Ipv4": { "addr": 176159490 } } },
              "socket_type": 0
            }
          ]
        }"#;
        let list = parse_port_forward_json(sample);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].proto, "tcp");
        assert_eq!(list[0].bind_addr, "127.0.0.1:21299");
        assert_eq!(list[0].dst_addr, "10.127.251.2:21118");
    }

    #[test]
    fn parses_windows_tasklist_pid_check() {
        let found = "\"easytier-core.exe\",\"4812\",\"Console\",\"1\",\"18,432 K\"\r\n";
        assert!(parse_windows_tasklist_has_pid(found, 4812));
        assert!(!parse_windows_tasklist_has_pid(found, 9999));

        let not_found = "INFO: No tasks are running which match the specified criteria.\r\n";
        assert!(!parse_windows_tasklist_has_pid(not_found, 4812));
    }

    #[test]
    fn extracts_windows_easytier_archive_with_runtime_sidecars() {
        use std::io::Write;

        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut buf);
            let opts = zip::write::SimpleFileOptions::default();
            zw.add_directory("easytier-windows-x86_64/", opts).unwrap();
            for (name, body) in [
                (
                    "easytier-windows-x86_64/easytier-core.exe",
                    b"core" as &[u8],
                ),
                ("easytier-windows-x86_64/easytier-cli.exe", b"cli"),
                ("easytier-windows-x86_64/Packet.dll", b"packet-dll"),
                ("easytier-windows-x86_64/wintun.dll", b"wintun-dll"),
                ("easytier-windows-x86_64/WinDivert64.sys", b"windivert"),
                ("easytier-windows-x86_64/easytier-web.exe", b"web"),
                ("easytier-windows-x86_64/easytier-web-embed.exe", b"embed"),
            ] {
                zw.start_file(name, opts).unwrap();
                zw.write_all(body).unwrap();
            }
            zw.finish().unwrap();
        }

        let tmp = tempfile::tempdir().unwrap();
        let (core, cli) = extract_easytier_archive(buf.get_ref(), tmp.path(), true, false).unwrap();
        assert_eq!(core, tmp.path().join("easytier-core.exe"));
        assert_eq!(cli, tmp.path().join("easytier-cli.exe"));
        assert!(tmp.path().join("Packet.dll").is_file());
        assert!(tmp.path().join("wintun.dll").is_file());
        assert!(tmp.path().join("WinDivert64.sys").is_file());
        assert!(!tmp.path().join("easytier-web.exe").exists());
        assert!(!tmp.path().join("easytier-web-embed.exe").exists());
        assert!(missing_windows_sidecars_in_dir(tmp.path()).is_empty());
    }

    #[test]
    fn detects_missing_windows_sidecars_case_insensitively() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            missing_windows_sidecars_in_dir(tmp.path()),
            vec!["Packet.dll", "wintun.dll"]
        );

        fs::write(tmp.path().join("packet.dll"), b"dll").unwrap();
        assert_eq!(
            missing_windows_sidecars_in_dir(tmp.path()),
            vec!["wintun.dll"]
        );

        fs::write(tmp.path().join("WINTUN.DLL"), b"dll").unwrap();
        assert!(missing_windows_sidecars_in_dir(tmp.path()).is_empty());
    }
}
