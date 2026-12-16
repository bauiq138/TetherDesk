use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command as StdCommand, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindow, WindowEvent};

use tether_core::config::{
    first_host_ip, generate_network_credentials, pick_free_subnet, DevicePreference, NetworkConfig,
    RuntimeMode, SavedForwardRule, TetherConfig, ASSIST_TARGET_IP,
    DEFAULT_ASSIST_LOCAL_FORWARD_PORT, DEFAULT_ASSIST_RPC_PORT, DEFAULT_ASSIST_SUBNET,
};
use tether_core::doctor::{self, DiagnosticReport};
use tether_core::easytier::{
    self, AssistSessionGuard, AssistTunnelSpec, EnrichedMeshDevice, LocalNodeStatus,
};
use tether_core::ide::{self, DetectedIde, IdeKind};
use tether_core::pack::{self, ScriptOs};
use tether_core::peers::{self, PeerSelection};
use tether_core::platform::{current_platform, occupied_ipv4_subnets, OsKind};
use tether_core::rustdesk::{self, RUSTDESK_DIRECT_PORT};
use tether_core::ssh::{self, SshHostEntry};
use tether_core::token::{self, TokenMode, TokenPayload, DEFAULT_ASSIST_TTL_SECS};

mod boot_task;

struct ActiveAssist {
    guard: AssistSessionGuard,
    role: String,
    network_name: String,
    local_forward: Option<String>,
    token: Option<String>,
    pin: Option<String>,
    join_command: Option<String>,
    macos_script: Option<String>,
    linux_script: Option<String>,
    windows_script: Option<String>,
    expires_at: Option<i64>,
    rustdesk_backup: Option<(PathBuf, Vec<u8>)>,
}

#[derive(Default)]
struct AppState {
    assist: Mutex<Option<ActiveAssist>>,
    pending_deeplink: Mutex<Option<String>>,
    ide_cache: Mutex<Option<(Instant, Vec<DetectedIde>)>>,
    tray_available: AtomicBool,
}

impl AppState {
    async fn cached_detected_ides(&self) -> Vec<DetectedIde> {
        {
            let guard = self.ide_cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((ts, ides)) = guard.as_ref() {
                if ts.elapsed() < Duration::from_secs(60) {
                    return ides.clone();
                }
            }
        }
        let fresh = tokio::task::spawn_blocking(ide::detect_installed_ides)
            .await
            .unwrap_or_default();
        let mut guard = self.ide_cache.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some((Instant::now(), fresh.clone()));
        fresh
    }

    fn teardown_assist(&self) -> bool {
        let mut slot = self.assist.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut active) = slot.take() {
            active.guard.stop();
            if let Some((path, bytes)) = active.rustdesk_backup.take() {
                let _ = std::fs::write(path, bytes);
            }
            return true;
        }
        false
    }
}

#[derive(Debug, Clone, Serialize)]
struct AssistSnapshot {
    active: bool,
    role: String,
    network_name: String,
    local_forward: Option<String>,
    rpc_portal: String,
    token: Option<String>,
    pin: Option<String>,
    join_command: Option<String>,
    macos_script: Option<String>,
    linux_script: Option<String>,
    windows_script: Option<String>,
    expires_at: Option<i64>,
    remote_connected: bool,
}

#[derive(Debug, Clone, Serialize)]
struct ProfileSummary {
    network_name: String,
    display_name: Option<String>,
    subnet: String,
    no_tun: bool,
    private_only: bool,
    peer_count: usize,
    is_active: bool,
}

#[derive(Debug, Clone, Serialize)]
struct ActiveForwardView {
    label: String,
    remote_host: String,
    remote_ip: String,
    remote_port: u16,
    local_bind: String,
    local_port: u16,
    active: bool,
}

#[derive(Debug, Clone, Serialize)]
struct OverviewPayload {
    runtime_mode: RuntimeMode,
    rpc_portal: String,
    instance_name: String,
    hostname: String,
    network_name: Option<String>,
    subnet: Option<String>,
    configured_peers: Vec<String>,
    custom_peers: Vec<String>,
    private_only: bool,
    profiles: Vec<ProfileSummary>,
    custom_forwards: Vec<ActiveForwardView>,
    device_prefs: BTreeMap<String, DevicePreference>,
    detected_ides: Vec<DetectedIde>,
    node: LocalNodeStatus,
    devices: Vec<EnrichedMeshDevice>,
    ssh_synced: bool,
    assist: Option<AssistSnapshot>,
}

#[derive(Debug, Clone, Deserialize)]
struct InitMeshReq {
    name: Option<String>,
    subnet: Option<String>,
    fixed_ip: Option<String>,
    use_pin: bool,
    no_tun: bool,
    #[serde(default)]
    custom_peers: Vec<String>,
    #[serde(default)]
    private_only: bool,
}

#[derive(Debug, Clone, Serialize)]
struct InitMeshRes {
    network_name: String,
    subnet: String,
    seed_ip: String,
    pid: u32,
    peers: Vec<String>,
    token: String,
    pin: Option<String>,
    join_command: String,
}

#[derive(Debug, Clone, Serialize)]
struct TokenPreview {
    mode: TokenMode,
    network_name: String,
    subnet: String,
    peer_count: usize,
    display_name: Option<String>,
    ssh_key_fingerprint: Option<String>,
    ssh_key_comment: Option<String>,
    pin_required: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct JoinMeshReq {
    token: String,
    pin: Option<String>,
    fixed_ip: Option<String>,
    no_tun: bool,
    accept_ssh_key: bool,
}

#[derive(Debug, Clone, Serialize)]
struct JoinMeshRes {
    network_name: String,
    subnet: String,
    pid: u32,
    rustdesk_note: String,
    ssh_key_installed: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
struct PackExportRes {
    command: String,
    macos_script: String,
    linux_script: String,
    windows_script: String,
    pin: Option<String>,
}

#[tauri::command]
async fn get_overview(
    sync_ssh: bool,
    state: State<'_, AppState>,
) -> Result<OverviewPayload, String> {
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let node = easytier::query_node_status_async(&cfg).await;

    // Keep the boot-time config file in step with the target network's saved settings.
    if let Some(settings) = read_settings_file().filter(|s| s.boot_connect) {
        boot_task::refresh_config(&cfg, &settings);
    }

    let saved_forwards = cfg
        .network
        .as_ref()
        .map(|n| n.custom_forwards.clone())
        .unwrap_or_default();

    let (devices_res, live_forwards, detected_ides) = if node.running {
        let forwards_fut = async {
            if saved_forwards.is_empty() {
                Vec::new()
            } else {
                easytier::list_port_forwards_async(&cfg)
                    .await
                    .unwrap_or_default()
            }
        };
        let (dev_r, fwds, ides) = tokio::join!(
            easytier::inspect_mesh_devices(&cfg, &node, Duration::from_millis(1200)),
            forwards_fut,
            state.cached_detected_ides(),
        );
        (dev_r.ok(), fwds, ides)
    } else {
        (None, Vec::new(), state.cached_detected_ides().await)
    };

    let mut devices = Vec::new();
    let mut ssh_synced = false;

    if let Some(enriched) = devices_res {
        devices = enriched;

        if sync_ssh {
            let entries: Vec<SshHostEntry> = devices
                .iter()
                .filter(|d| !d.is_local && !d.ipv4.is_empty())
                .map(|d| SshHostEntry {
                    alias: d.ssh_alias.clone(),
                    hostname_ip: d.ssh_host.clone(),
                    user: cfg
                        .device_pref(&d.hostname)
                        .and_then(|p| p.ssh_user.clone()),
                    port: d.ssh_port,
                })
                .collect();
            if let Ok(path) = ssh::default_ssh_config_path() {
                ssh_synced = ssh::sync_ssh_config(&path, &entries).unwrap_or(false);
            }
        }
    }
    let custom_forwards: Vec<ActiveForwardView> = saved_forwards
        .into_iter()
        .map(|rule| {
            let dst = format!("{}:{}", rule.remote_ip, rule.remote_port);
            let matched = live_forwards.iter().find(|f| {
                f.dst_addr == dst && f.bind_addr.ends_with(&format!(":{}", rule.local_port))
            });
            let (local_bind, active) = match matched {
                Some(hit) => (hit.bind_addr.clone(), true),
                None => (format!("127.0.0.1:{}", rule.local_port), false),
            };
            ActiveForwardView {
                label: rule.label,
                remote_host: rule.remote_host,
                remote_ip: rule.remote_ip,
                remote_port: rule.remote_port,
                local_bind,
                local_port: rule.local_port,
                active,
            }
        })
        .collect();

    let active_net_name = cfg.network.as_ref().map(|n| n.network_name.clone());
    let profiles: Vec<ProfileSummary> = cfg
        .all_profiles()
        .into_iter()
        .map(|p| ProfileSummary {
            is_active: active_net_name.as_deref() == Some(p.network_name.as_str()),
            peer_count: p.effective_peers().len(),
            network_name: p.network_name,
            display_name: p.display_name,
            subnet: p.subnet,
            no_tun: p.no_tun,
            private_only: p.private_only,
        })
        .collect();

    // Auto-teardown expired assist session before building snapshot
    {
        let expired = {
            let slot = state.assist.lock().unwrap_or_else(|e| e.into_inner());
            slot.as_ref()
                .and_then(|a| a.expires_at)
                .map(|exp| Utc::now().timestamp() > exp)
                .unwrap_or(false)
        };
        if expired {
            state.teardown_assist();
        }
    }

    // Clone assist metadata before releasing Mutex so RPC polling never blocks lock holders.
    let assist_meta = {
        let slot = state.assist.lock().unwrap_or_else(|e| e.into_inner());
        slot.as_ref().map(|a| {
            (
                a.guard.cli_bin.clone(),
                a.guard.rpc_portal.clone(),
                AssistSnapshot {
                    active: true,
                    role: a.role.clone(),
                    network_name: a.network_name.clone(),
                    local_forward: a.local_forward.clone(),
                    rpc_portal: a.guard.rpc_portal.clone(),
                    token: a.token.clone(),
                    pin: a.pin.clone(),
                    join_command: a.join_command.clone(),
                    macos_script: a.macos_script.clone(),
                    linux_script: a.linux_script.clone(),
                    windows_script: a.windows_script.clone(),
                    expires_at: a.expires_at,
                    remote_connected: false,
                },
            )
        })
    };

    let assist = if let Some((cli_bin, rpc_portal, mut snap)) = assist_meta {
        let remote_connected = tokio::task::spawn_blocking(move || {
            easytier::query_peers_at_rpc(&cli_bin, &rpc_portal)
                .map(|list| {
                    list.iter()
                        .any(|p| !p.is_local && !p.is_public_server && !p.ipv4.is_empty())
                })
                .unwrap_or(false)
        })
        .await
        .unwrap_or(false);
        snap.remote_connected = remote_connected;
        Some(snap)
    } else {
        None
    };

    Ok(OverviewPayload {
        runtime_mode: cfg.runtime_mode,
        rpc_portal: cfg.rpc_portal(),
        instance_name: cfg.instance_name.clone(),
        hostname: cfg.hostname.clone(),
        network_name: cfg.network.as_ref().map(|n| n.network_name.clone()),
        subnet: cfg.network.as_ref().map(|n| n.subnet.clone()),
        configured_peers: cfg
            .network
            .as_ref()
            .map(|n| n.effective_peers())
            .unwrap_or_default(),
        custom_peers: cfg
            .network
            .as_ref()
            .map(|n| n.custom_peers.clone())
            .unwrap_or_default(),
        private_only: cfg
            .network
            .as_ref()
            .map(|n| n.private_only)
            .unwrap_or(false),
        profiles,
        custom_forwards,
        device_prefs: cfg.device_prefs.clone(),
        detected_ides,
        node,
        devices,
        ssh_synced,
        assist,
    })
}

#[tauri::command]
async fn init_mesh(req: InitMeshReq) -> Result<InitMeshRes, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    cfg.validate_isolation().map_err(|e| e.to_string())?;

    let (network_name, network_secret) = generate_network_credentials(req.name.as_deref());
    let subnet = match req.subnet.filter(|s| !s.trim().is_empty()) {
        Some(s) => s,
        None => {
            let occupied = occupied_ipv4_subnets();
            pick_free_subnet(&occupied)
                .map_err(|e| e.to_string())?
                .to_string()
        }
    };
    let seed_ip = match req.fixed_ip.filter(|s| !s.trim().is_empty()) {
        Some(ip) => ip,
        None => first_host_ip(&subnet)
            .map_err(|e| e.to_string())?
            .to_string(),
    };

    let custom_peers: Vec<String> = req
        .custom_peers
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let public_peers = if req.private_only {
        if custom_peers.is_empty() {
            return Err("Private-only mode requires at least one custom peer URI (e.g. tcp://your-vps:11010).".into());
        }
        Vec::new()
    } else {
        let sel = peers::discover_and_select_peers(&network_name, &custom_peers)
            .await
            .map_err(|e| e.to_string())?;
        sel.combined
    };

    let net_cfg = NetworkConfig {
        network_name: network_name.clone(),
        network_secret: network_secret.clone(),
        subnet: subnet.clone(),
        dhcp: false,
        fixed_ip: Some(seed_ip.clone()),
        peers: public_peers,
        display_name: req.name.clone(),
        created_at: Utc::now(),
        latency_first: true,
        enable_kcp_proxy: true,
        no_tun: req.no_tun,
        custom_peers,
        private_only: req.private_only,
        custom_forwards: Vec::new(),
    };
    let effective_peers = net_cfg.effective_peers();
    cfg.network = Some(net_cfg);
    cfg.upsert_active_profile();
    cfg.validate_isolation().map_err(|e| e.to_string())?;
    cfg.save().map_err(|e| e.to_string())?;

    let pid = easytier::start_mesh_daemon(&cfg, req.no_tun)
        .await
        .map_err(|e| e.to_string())?;

    let ssh_pubkey = ssh::read_local_public_key()
        .ok()
        .flatten()
        .map(|k| k.raw_line);

    let payload = TokenPayload {
        version: 1,
        mode: TokenMode::Mesh,
        network_name: network_name.clone(),
        network_secret,
        subnet: subnet.clone(),
        peers: effective_peers.clone(),
        display_name: req.name,
        ssh_pubkey,
        assist_target_ip: None,
        assist_target_port: None,
        issued_at: Some(Utc::now().timestamp()),
        expires_at: None,
    };

    let pin = req.use_pin.then(token::generate_pin);
    let token_str = token::encode_token(&payload, pin.as_deref()).map_err(|e| e.to_string())?;
    let join_command = pack::render_join_command(&token_str, pin.is_some(), false);

    Ok(InitMeshRes {
        network_name,
        subnet,
        seed_ip,
        pid,
        peers: effective_peers,
        token: token_str,
        pin,
        join_command,
    })
}

#[tauri::command]
fn inspect_token(token_str: String, pin: Option<String>) -> Result<TokenPreview, String> {
    let protected = token::is_pin_protected(&token_str).map_err(|e| e.to_string())?;
    let clean_pin = pin.filter(|s| !s.trim().is_empty());
    if protected && clean_pin.is_none() {
        return Ok(TokenPreview {
            mode: TokenMode::Mesh,
            network_name: "(PIN encrypted)".into(),
            subnet: "-".into(),
            peer_count: 0,
            display_name: None,
            ssh_key_fingerprint: None,
            ssh_key_comment: None,
            pin_required: true,
        });
    }

    let payload =
        token::decode_token(&token_str, clean_pin.as_deref()).map_err(|e| e.to_string())?;
    let key_info = payload
        .ssh_pubkey
        .as_deref()
        .and_then(|l| ssh::parse_public_key(l).ok());

    Ok(TokenPreview {
        mode: payload.mode,
        network_name: payload.network_name,
        subnet: payload.subnet,
        peer_count: payload.peers.len(),
        display_name: payload.display_name,
        ssh_key_fingerprint: key_info.as_ref().map(|k| k.fingerprint_sha256.clone()),
        ssh_key_comment: key_info.and_then(|k| k.comment),
        pin_required: false,
    })
}

#[tauri::command]
async fn join_mesh(req: JoinMeshReq) -> Result<JoinMeshRes, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    cfg.validate_isolation().map_err(|e| e.to_string())?;

    let clean_pin = req.pin.filter(|s| !s.trim().is_empty());
    let payload =
        token::decode_token(&req.token, clean_pin.as_deref()).map_err(|e| e.to_string())?;
    if payload.mode != TokenMode::Mesh {
        return Err(
            "This token is an Assist token. Switch to the Remote Assist tab to join.".into(),
        );
    }

    easytier::ensure_binaries(&cfg)
        .await
        .map_err(|e| e.to_string())?;

    let user_supplied_ip = req
        .fixed_ip
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let fixed_ip = match req.fixed_ip.filter(|s| !s.trim().is_empty()) {
        Some(ip) => ip,
        None => {
            let device_id = cfg.stable_device_id();
            tether_core::config::deterministic_member_ip_with_seed(
                &payload.subnet,
                &cfg.hostname,
                &device_id,
                &[],
            )
            .map_err(|e| e.to_string())?
            .to_string()
        }
    };
    cfg.network = Some(NetworkConfig {
        network_name: payload.network_name.clone(),
        network_secret: payload.network_secret.clone(),
        subnet: payload.subnet.clone(),
        dhcp: false,
        fixed_ip: Some(fixed_ip),
        peers: payload.peers.clone(),
        display_name: payload.display_name.clone(),
        created_at: Utc::now(),
        latency_first: true,
        enable_kcp_proxy: true,
        no_tun: req.no_tun,
        custom_peers: Vec::new(),
        private_only: false,
        custom_forwards: Vec::new(),
    });
    cfg.upsert_active_profile();
    cfg.validate_isolation().map_err(|e| e.to_string())?;
    cfg.save().map_err(|e| e.to_string())?;

    let mut pid = easytier::start_mesh_daemon(&cfg, req.no_tun)
        .await
        .map_err(|e| e.to_string())?;

    if !user_supplied_ip {
        if let Ok(Some(_reassigned)) = easytier::reconcile_ip_collision(&mut cfg, req.no_tun).await
        {
            if let Some(new_pid) = easytier::read_managed_pid(&cfg) {
                pid = new_pid;
            }
        }
    }

    // RustDesk boundary: only ensure direct-server='Y', NEVER touch passwords
    let rustdesk_note = if let Some(dir) = current_platform().rustdesk_config_dir() {
        match rustdesk::enable_direct_server(&dir) {
            Ok(res) => {
                if res.changed {
                    "Enabled direct-server = 'Y' (passwords untouched)".to_string()
                } else {
                    "direct-server = 'Y' already enabled".to_string()
                }
            }
            Err(e) => format!("RustDesk check skipped: {e}"),
        }
    } else {
        "RustDesk not detected".to_string()
    };

    let mut ssh_key_installed = None;
    if req.accept_ssh_key {
        if let Some(pk) = &payload.ssh_pubkey {
            if let Ok(info) = ssh::parse_public_key(pk) {
                let ak = ssh::default_authorized_keys_path().map_err(|e| e.to_string())?;
                let added = ssh::install_authorized_key(&ak, &info).map_err(|e| e.to_string())?;
                ssh_key_installed = Some(added);
            }
        }
    }

    Ok(JoinMeshRes {
        network_name: payload.network_name,
        subnet: payload.subnet,
        pid,
        rustdesk_note,
        ssh_key_installed,
    })
}

#[tauri::command]
fn stop_mesh() -> Result<bool, String> {
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    easytier::stop_mesh_daemon(&cfg).map_err(|e| e.to_string())
}

const LINUX_SSH_TERMINALS: &[(&str, &[&str])] = &[
    ("gnome-terminal", &["--", "ssh"]),
    ("ptyxis", &["--", "ssh"]),
    ("konsole", &["-e", "ssh"]),
    ("kitty", &["ssh"]),
    ("alacritty", &["-e", "ssh"]),
    ("x-terminal-emulator", &["-e", "ssh"]),
];

fn find_executable_in_path(program: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn select_linux_terminal_command<F>(target: &str, mut exists: F) -> Option<(String, Vec<String>)>
where
    F: FnMut(&str) -> bool,
{
    for (bin, prefix_args) in LINUX_SSH_TERMINALS {
        if exists(bin) {
            let mut args: Vec<String> = prefix_args.iter().map(|s| (*s).to_string()).collect();
            args.push(target.to_string());
            return Some(((*bin).to_string(), args));
        }
    }
    None
}

fn spawn_detached(program: &str, args: &[&str]) -> Result<(), std::io::Error> {
    let mut cmd = StdCommand::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().map(|_| ())
}

fn is_safe_ssh_target(target: &str) -> bool {
    !target.is_empty()
        && target.len() <= 128
        && !target.starts_with('-')
        && target
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '@'))
}

#[tauri::command]
fn open_device(target: String, via_ssh: bool) -> Result<String, String> {
    if via_ssh {
        let trimmed = target.trim();
        if !is_safe_ssh_target(trimmed) {
            return Err("Invalid SSH target identifier".into());
        }
        let plat = current_platform();
        match plat.os_kind() {
            OsKind::MacOs => {
                let script = format!(
                    "tell application \"Terminal\" to do script \"ssh {}\"",
                    trimmed
                );
                StdCommand::new("osascript")
                    .args(["-e", &script])
                    .spawn()
                    .map_err(|e| format!("failed to launch Terminal: {e}"))?;
                Ok(format!("Opened Terminal SSH to {trimmed}"))
            }
            OsKind::Linux => {
                let (bin, args) = select_linux_terminal_command(trimmed, |p| {
                    find_executable_in_path(p).is_some()
                })
                .ok_or_else(|| {
                    "No supported terminal emulator found (checked gnome-terminal, ptyxis, konsole, kitty, alacritty, x-terminal-emulator)".to_string()
                })?;
                let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
                spawn_detached(&bin, &arg_refs)
                    .map_err(|e| format!("failed to launch SSH terminal `{bin}`: {e}"))?;
                Ok(format!("Opened SSH terminal ({bin}) to {trimmed}"))
            }
            OsKind::Windows => {
                if find_executable_in_path("wt.exe").is_some() {
                    StdCommand::new("wt.exe")
                        .args(["ssh", trimmed])
                        .spawn()
                        .map_err(|e| format!("failed to launch Windows Terminal: {e}"))?;
                    Ok(format!("Opened Windows Terminal SSH to {trimmed}"))
                } else {
                    StdCommand::new("powershell.exe")
                        .args(["-NoExit", "-Command", &format!("ssh {trimmed}")])
                        .spawn()
                        .map_err(|e| format!("failed to launch PowerShell SSH: {e}"))?;
                    Ok(format!("Opened PowerShell SSH to {trimmed}"))
                }
            }
        }
    } else {
        current_platform()
            .launch_rustdesk_connect(&target)
            .map_err(|e| e.to_string())?;
        Ok(format!("Launched RustDesk direct connection to {target}"))
    }
}

#[tauri::command]
fn export_pack(use_pin: bool) -> Result<PackExportRes, String> {
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let net = cfg
        .network
        .as_ref()
        .ok_or_else(|| "No active mesh network configured yet.".to_string())?;
    let ssh_pubkey = ssh::read_local_public_key()
        .ok()
        .flatten()
        .map(|k| k.raw_line);

    let payload = TokenPayload {
        version: 1,
        mode: TokenMode::Mesh,
        network_name: net.network_name.clone(),
        network_secret: net.network_secret.clone(),
        subnet: net.subnet.clone(),
        peers: net.effective_peers(),
        display_name: net.display_name.clone(),
        ssh_pubkey,
        assist_target_ip: None,
        assist_target_port: None,
        issued_at: Some(Utc::now().timestamp()),
        expires_at: None,
    };

    let pin = use_pin.then(token::generate_pin);
    let token_str = token::encode_token(&payload, pin.as_deref()).map_err(|e| e.to_string())?;
    Ok(PackExportRes {
        command: pack::render_join_command(&token_str, pin.is_some(), false),
        macos_script: pack::render_mesh_bootstrap_script(
            &payload,
            &token_str,
            pin.is_some(),
            ScriptOs::MacOs,
        ),
        linux_script: pack::render_mesh_bootstrap_script(
            &payload,
            &token_str,
            pin.is_some(),
            ScriptOs::Linux,
        ),
        windows_script: pack::render_mesh_bootstrap_script(
            &payload,
            &token_str,
            pin.is_some(),
            ScriptOs::Windows,
        ),
        pin,
    })
}

#[tauri::command]
async fn start_assist_host(
    port: Option<u16>,
    use_pin: bool,
    ttl_minutes: Option<u64>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<AssistSnapshot, String> {
    state.teardown_assist();

    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let (network_name, network_secret) = generate_network_credentials(Some("assist"));
    let selection = peers::discover_and_select_peers(&network_name, &[])
        .await
        .map_err(|e| e.to_string())?;

    let local_port =
        easytier::pick_free_local_port(port.unwrap_or(DEFAULT_ASSIST_LOCAL_FORWARD_PORT));
    let rpc_port = easytier::pick_free_local_port(DEFAULT_ASSIST_RPC_PORT);

    let now_ts = Utc::now().timestamp();
    let ttl_secs = ttl_minutes
        .map(|m| m.saturating_mul(60))
        .unwrap_or(DEFAULT_ASSIST_TTL_SECS);
    let expires_at = (ttl_secs > 0).then(|| now_ts + ttl_secs as i64);

    let payload = TokenPayload {
        version: 1,
        mode: TokenMode::Assist,
        network_name: network_name.clone(),
        network_secret: network_secret.clone(),
        subnet: DEFAULT_ASSIST_SUBNET.to_string(),
        peers: selection.combined.clone(),
        display_name: Some("Remote Assist".into()),
        ssh_pubkey: None,
        assist_target_ip: Some(ASSIST_TARGET_IP.to_string()),
        assist_target_port: Some(RUSTDESK_DIRECT_PORT),
        issued_at: Some(now_ts),
        expires_at,
    };

    let pin = use_pin.then(token::generate_pin);
    let token_str = token::encode_token(&payload, pin.as_deref()).map_err(|e| e.to_string())?;
    let join_cmd = pack::render_join_command(&token_str, pin.is_some(), true);
    let macos_script = pack::render_assist_target_script(&payload, ScriptOs::MacOs);
    let linux_script = pack::render_assist_target_script(&payload, ScriptOs::Linux);
    let windows_script = pack::render_assist_target_script(&payload, ScriptOs::Windows);

    let spec = AssistTunnelSpec {
        network_name: network_name.clone(),
        network_secret,
        peers: selection.combined,
        is_helper: true,
        local_forward_port: local_port,
        target_rustdesk_port: RUSTDESK_DIRECT_PORT,
        rpc_port,
    };

    let guard = AssistSessionGuard::spawn(&cfg, &spec)
        .await
        .map_err(|e| e.to_string())?;
    let rpc_portal = guard.rpc_portal.clone();
    let local_forward = guard.local_bind.clone();

    let snap = AssistSnapshot {
        active: true,
        role: "host".into(),
        network_name: network_name.clone(),
        local_forward: local_forward.clone(),
        rpc_portal,
        token: Some(token_str.clone()),
        pin: pin.clone(),
        join_command: Some(join_cmd.clone()),
        macos_script: Some(macos_script.clone()),
        linux_script: Some(linux_script.clone()),
        windows_script: Some(windows_script.clone()),
        expires_at,
        remote_connected: false,
    };

    {
        let mut slot = state.assist.lock().unwrap_or_else(|e| e.into_inner());
        *slot = Some(ActiveAssist {
            guard,
            role: "host".into(),
            network_name: network_name.clone(),
            local_forward,
            token: Some(token_str),
            pin,
            join_command: Some(join_cmd),
            macos_script: Some(macos_script),
            linux_script: Some(linux_script),
            windows_script: Some(windows_script),
            expires_at,
            rustdesk_backup: None,
        });
    }

    if ttl_secs > 0 {
        let handle = app.clone();
        let expected_net = network_name;
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(ttl_secs)).await;
            let st = handle.state::<AppState>();
            let should_stop = {
                let slot = st.assist.lock().unwrap_or_else(|e| e.into_inner());
                slot.as_ref()
                    .map(|a| a.network_name == expected_net)
                    .unwrap_or(false)
            };
            if should_stop {
                st.teardown_assist();
            }
        });
    }

    Ok(snap)
}

#[tauri::command]
async fn start_assist_join(
    token_str: String,
    pin: Option<String>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<AssistSnapshot, String> {
    state.teardown_assist();

    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let clean_pin = pin.filter(|s| !s.trim().is_empty());
    let payload =
        token::decode_token(&token_str, clean_pin.as_deref()).map_err(|e| e.to_string())?;
    if payload.mode != TokenMode::Assist {
        return Err("This token is a Mesh token. Use the Mesh tab to join.".into());
    }

    let rustdesk_backup = if let Some(dir) = current_platform().rustdesk_config_dir() {
        let cfg2 = dir.join("RustDesk2.toml");
        let original = std::fs::read(&cfg2).ok();
        let res = rustdesk::enable_direct_server(&dir).map_err(|e| e.to_string())?;
        if res.changed {
            original.map(|b| (cfg2, b))
        } else {
            None
        }
    } else {
        None
    };

    let rpc_port = easytier::pick_free_local_port(DEFAULT_ASSIST_RPC_PORT + 10);
    let spec = AssistTunnelSpec {
        network_name: payload.network_name.clone(),
        network_secret: payload.network_secret.clone(),
        peers: payload.peers.clone(),
        is_helper: false,
        local_forward_port: 0,
        target_rustdesk_port: payload.assist_target_port.unwrap_or(RUSTDESK_DIRECT_PORT),
        rpc_port,
    };

    let guard = AssistSessionGuard::spawn(&cfg, &spec)
        .await
        .map_err(|e| e.to_string())?;
    let rpc_portal = guard.rpc_portal.clone();
    let expires_at = payload.expires_at;
    let remaining_secs = payload
        .remaining_ttl_secs()
        .and_then(|s| u64::try_from(s.max(1)).ok());

    let snap = AssistSnapshot {
        active: true,
        role: "target".into(),
        network_name: payload.network_name.clone(),
        local_forward: None,
        rpc_portal,
        token: None,
        pin: None,
        join_command: None,
        macos_script: None,
        linux_script: None,
        windows_script: None,
        expires_at,
        remote_connected: false,
    };

    {
        let mut slot = state.assist.lock().unwrap_or_else(|e| e.into_inner());
        *slot = Some(ActiveAssist {
            guard,
            role: "target".into(),
            network_name: payload.network_name.clone(),
            local_forward: None,
            token: None,
            pin: None,
            join_command: None,
            macos_script: None,
            linux_script: None,
            windows_script: None,
            expires_at,
            rustdesk_backup,
        });
    }

    if let Some(wait_secs) = remaining_secs {
        let handle = app.clone();
        let expected_net = payload.network_name;
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(wait_secs)).await;
            let st = handle.state::<AppState>();
            let should_stop = {
                let slot = st.assist.lock().unwrap_or_else(|e| e.into_inner());
                slot.as_ref()
                    .map(|a| a.network_name == expected_net)
                    .unwrap_or(false)
            };
            if should_stop {
                st.teardown_assist();
            }
        });
    }

    Ok(snap)
}

#[tauri::command]
fn stop_assist(state: State<'_, AppState>) -> bool {
    state.teardown_assist()
}

#[tauri::command]
async fn run_doctor() -> Result<DiagnosticReport, String> {
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    Ok(doctor::run_doctor(&cfg).await)
}

#[tauri::command]
async fn apply_doctor_fix(kind: String) -> Result<String, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    match kind.as_str() {
        "enable_rustdesk_direct_server" => {
            let dir = current_platform()
                .rustdesk_config_dir()
                .ok_or_else(|| "RustDesk config dir not found".to_string())?;
            let res = rustdesk::enable_direct_server(&dir).map_err(|e| e.to_string())?;
            Ok(format!(
                "Updated {} (direct-server = 'Y', passwords preserved)",
                res.config_path.display()
            ))
        }
        "refresh_bootstrap_peers" => {
            let net = cfg
                .network
                .as_mut()
                .ok_or_else(|| "No active mesh network configured".to_string())?;
            let sel = peers::discover_and_select_peers(&net.network_name, &[])
                .await
                .map_err(|e| e.to_string())?;
            net.peers = sel.combined.clone();
            cfg.save().map_err(|e| e.to_string())?;
            let reloaded = easytier::reload_mesh_daemon_if_running(&cfg)
                .await
                .map_err(|e| e.to_string())?;
            let reload_note = match reloaded {
                Some(pid) => format!(" (reloaded daemon PID {pid})"),
                None => String::new(),
            };
            Ok(format!(
                "Updated deterministic peers: {}{reload_note}",
                sel.combined.join(", ")
            ))
        }
        "sync_ssh_config" => {
            let node = easytier::query_node_status_async(&cfg).await;
            let devices = easytier::inspect_mesh_devices(&cfg, &node, Duration::from_millis(650))
                .await
                .map_err(|e| e.to_string())?;
            let entries: Vec<SshHostEntry> = devices
                .into_iter()
                .filter(|d| !d.is_local && !d.ipv4.is_empty())
                .map(|d| SshHostEntry {
                    alias: d.ssh_alias,
                    hostname_ip: d.ssh_host,
                    user: cfg
                        .device_pref(&d.hostname)
                        .and_then(|p| p.ssh_user.clone()),
                    port: d.ssh_port,
                })
                .collect();
            let path = ssh::default_ssh_config_path().map_err(|e| e.to_string())?;
            ssh::sync_ssh_config(&path, &entries).map_err(|e| e.to_string())?;
            Ok(format!("Synced managed SSH block at {}", path.display()))
        }
        other => Err(format!("Unsupported fix kind: {other}")),
    }
}

#[tauri::command]
async fn refresh_peers(apply: bool) -> Result<PeerSelection, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let net_name = cfg
        .network
        .as_ref()
        .map(|n| n.network_name.clone())
        .unwrap_or_else(|| "tether-default-preview".to_string());
    let sel = peers::discover_and_select_peers(&net_name, &[])
        .await
        .map_err(|e| e.to_string())?;
    if apply {
        if let Some(net) = &mut cfg.network {
            net.peers = sel.combined.clone();
            cfg.save().map_err(|e| e.to_string())?;
            let _ = easytier::reload_mesh_daemon_if_running(&cfg).await;
        }
    }
    Ok(sel)
}

const GITHUB_REPO: &str = "1PengYuyan1/TetherDesk";
const GITHUB_RELEASES_URL: &str = "https://github.com/1PengYuyan1/TetherDesk/releases";
const GITHUB_LATEST_API: &str =
    "https://api.github.com/repos/1PengYuyan1/TetherDesk/releases/latest";

const DEFAULT_THEME: &str = "obsidian-mist";
const VALID_THEMES: &[&str] = &[
    "obsidian-mist",
    "aurora-midnight",
    "titanium-dusk",
    "deep-sequoia",
];

fn default_theme() -> String {
    DEFAULT_THEME.to_string()
}

fn is_valid_theme(theme: &str) -> bool {
    VALID_THEMES.contains(&theme)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    language: String,
    auto_update: bool,
    autostart: bool,
    #[serde(default = "default_theme")]
    theme: String,
    /// Saved network to auto-connect on app launch (`None` = feature disabled).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auto_connect_profile: Option<String>,
    /// Windows: also keep the network up from power-on, before any user signs in
    /// (boot-time scheduled task running the mesh daemon as SYSTEM).
    #[serde(default)]
    boot_connect: bool,
    /// Action line of the boot task as last registered; changes force a re-register.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    boot_task_action: Option<String>,
    /// True on Windows, where the boot-time task is available.
    #[serde(default)]
    boot_connect_available: bool,
    version: String,
    releases_url: String,
}

fn is_chinese_locale(raw: &str) -> bool {
    let primary = raw.split(':').next().unwrap_or("").trim();
    let lower = primary.to_ascii_lowercase();
    lower == "zh" || lower.starts_with("zh_") || lower.starts_with("zh-")
}

fn detect_language_from_locale_vars(
    lc_all: Option<&str>,
    lc_messages: Option<&str>,
    language: Option<&str>,
    lang: Option<&str>,
) -> String {
    for candidate in [lc_all, lc_messages, language, lang].into_iter().flatten() {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            continue;
        }
        return if is_chinese_locale(trimmed) {
            "zh".to_string()
        } else {
            "en".to_string()
        };
    }
    "auto".to_string()
}

fn detect_system_language() -> String {
    let lc_all = std::env::var("LC_ALL").ok();
    let lc_messages = std::env::var("LC_MESSAGES").ok();
    let language = std::env::var("LANGUAGE").ok();
    let lang = std::env::var("LANG").ok();
    detect_language_from_locale_vars(
        lc_all.as_deref(),
        lc_messages.as_deref(),
        language.as_deref(),
        lang.as_deref(),
    )
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: detect_system_language(),
            auto_update: true,
            autostart: false,
            theme: default_theme(),
            auto_connect_profile: None,
            boot_connect: false,
            boot_task_action: None,
            boot_connect_available: cfg!(windows),
            version: env!("CARGO_PKG_VERSION").to_string(),
            releases_url: GITHUB_RELEASES_URL.to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct UpdateSettingsReq {
    language: Option<String>,
    auto_update: Option<bool>,
    autostart: Option<bool>,
    theme: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct UpdateCheckResult {
    current_version: String,
    latest_version: String,
    has_update: bool,
    release_url: String,
    download_url: Option<String>,
    asset_name: Option<String>,
    asset_sha256: Option<String>,
    notes: Option<String>,
}

fn settings_file_path() -> Result<PathBuf, String> {
    let dir = TetherConfig::default_data_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("app_settings.json"))
}

#[cfg(target_os = "windows")]
const WINDOWS_RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(target_os = "windows")]
const WINDOWS_RUN_VALUE: &str = "TetherDesk";

#[cfg(not(target_os = "windows"))]
fn autostart_file_path() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    if cfg!(target_os = "macos") {
        Some(home.join("Library/LaunchAgents/io.tetherdesk.app.plist"))
    } else if cfg!(target_os = "linux") {
        Some(home.join(".config/autostart/tetherdesk.desktop"))
    } else {
        None
    }
}

fn is_autostart_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        StdCommand::new("reg")
            .args(["query", WINDOWS_RUN_KEY, "/v", WINDOWS_RUN_VALUE])
            .creation_flags(0x0800_0000)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        autostart_file_path().map(|p| p.exists()).unwrap_or(false)
    }
}

#[cfg_attr(target_os = "windows", allow(dead_code))]
fn resolve_linux_autostart_exec(
    appimage_env: Option<PathBuf>,
    home_dir: Option<&Path>,
    current_exe: Option<PathBuf>,
) -> String {
    if let Some(appimage) = appimage_env.filter(|p| p.is_file()) {
        return appimage.to_string_lossy().to_string();
    }
    if let Some(home) = home_dir {
        let deployed = home.join(".local/bin/tether-desktop");
        if deployed.is_file() {
            return deployed.to_string_lossy().to_string();
        }
    }
    current_exe
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "tether-desktop".into())
}

#[cfg_attr(target_os = "windows", allow(dead_code))]
fn render_linux_autostart_desktop(exec_path: &str) -> String {
    let quoted_exec = if exec_path.contains(' ') {
        format!("\"{exec_path}\"")
    } else {
        exec_path.to_string()
    };
    format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=TetherDesk\nComment=Encrypted P2P Mesh & Direct RustDesk\nExec={quoted_exec}\nIcon=tetherdesk\nTerminal=false\nStartupWMClass=tether-desktop\nX-GNOME-Autostart-enabled=true\n"
    )
}

fn set_os_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        if !enabled {
            let _ = StdCommand::new("reg")
                .args(["delete", WINDOWS_RUN_KEY, "/v", WINDOWS_RUN_VALUE, "/f"])
                .creation_flags(0x0800_0000)
                .output();
            return Ok(());
        }
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .map_err(|e| format!("failed to locate TetherDesk executable: {e}"))?;
        let quoted = format!("\"{exe}\"");
        let out = StdCommand::new("reg")
            .args([
                "add",
                WINDOWS_RUN_KEY,
                "/v",
                WINDOWS_RUN_VALUE,
                "/t",
                "REG_SZ",
                "/d",
                &quoted,
                "/f",
            ])
            .creation_flags(0x0800_0000)
            .output()
            .map_err(|e| format!("failed to enable Windows autostart: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "reg add failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let Some(path) = autostart_file_path() else {
            return Ok(());
        };
        if !enabled {
            if path.exists() {
                std::fs::remove_file(&path)
                    .map_err(|e| format!("failed to disable autostart: {e}"))?;
            }
            return Ok(());
        }

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        if cfg!(target_os = "macos") {
            let app_path = if PathBuf::from("/Applications/TetherDesk.app").exists() {
                "/Applications/TetherDesk.app/Contents/MacOS/tether-desktop".to_string()
            } else {
                std::env::current_exe()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| {
                        "/Applications/TetherDesk.app/Contents/MacOS/tether-desktop".into()
                    })
            };
            let plist = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>io.tetherdesk.app</string>
  <key>ProgramArguments</key>
  <array>
    <string>{app_path}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#
            );
            std::fs::write(&path, plist)
                .map_err(|e| format!("failed to enable macOS autostart: {e}"))?;
        } else if cfg!(target_os = "linux") {
            let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
            let home = dirs::home_dir();
            let exe = resolve_linux_autostart_exec(
                appimage,
                home.as_deref(),
                std::env::current_exe().ok(),
            );
            let desktop = render_linux_autostart_desktop(&exe);
            std::fs::write(&path, desktop)
                .map_err(|e| format!("failed to enable Linux autostart: {e}"))?;
        }
        Ok(())
    }
}

fn load_app_settings() -> AppSettings {
    let mut settings = settings_file_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<AppSettings>(&s).ok())
        .unwrap_or_default();
    settings.version = env!("CARGO_PKG_VERSION").to_string();
    settings.releases_url = GITHUB_RELEASES_URL.to_string();
    settings.autostart = is_autostart_enabled();
    if settings.language != "en" && settings.language != "zh" && settings.language != "auto" {
        settings.language = detect_system_language();
    }
    if !is_valid_theme(&settings.theme) {
        settings.theme = default_theme();
    }
    settings.boot_connect_available = cfg!(windows);
    if !settings.boot_connect_available {
        settings.boot_connect = false;
    }
    settings
}

/// Settings exactly as stored, without the OS probes in `load_app_settings`.
/// Cheap enough for the periodic overview poll.
fn read_settings_file() -> Option<AppSettings> {
    let raw = std::fs::read_to_string(settings_file_path().ok()?).ok()?;
    serde_json::from_str::<AppSettings>(&raw).ok()
}

/// Runs a boot-task operation off the async worker threads; it may block while the
/// user answers a Windows administrator (UAC) prompt.
async fn boot_task_blocking<F, T>(job: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(job)
        .await
        .map_err(|e| e.to_string())?
}

fn save_app_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_file_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, body).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_settings() -> AppSettings {
    load_app_settings()
}

#[tauri::command]
fn update_settings(req: UpdateSettingsReq) -> Result<AppSettings, String> {
    let mut cur = load_app_settings();
    if let Some(lang) = req.language {
        if lang == "zh" || lang == "en" {
            cur.language = lang;
        }
    }
    if let Some(auto_u) = req.auto_update {
        cur.auto_update = auto_u;
    }
    if let Some(auto_s) = req.autostart {
        set_os_autostart(auto_s)?;
        cur.autostart = is_autostart_enabled();
    }
    if let Some(theme) = req.theme {
        if is_valid_theme(&theme) {
            cur.theme = theme;
        }
    }
    save_app_settings(&cur)?;
    Ok(cur)
}

/// Enables/disables "auto-connect on launch": `Some(network_name)` selects the
/// saved network to connect automatically when TetherDesk opens; `None` disables.
#[tauri::command]
async fn set_auto_connect(network_name: Option<String>) -> Result<AppSettings, String> {
    let mut cur = load_app_settings();
    let trimmed = network_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(name) = trimmed {
        // Validate the target against saved profiles (match network_name or display_name).
        let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
        let matched = cfg.all_profiles().iter().any(|p| {
            p.network_name == name
                || p.display_name
                    .as_deref()
                    .map(|d| d.eq_ignore_ascii_case(name))
                    .unwrap_or(false)
        });
        if !matched {
            return Err(format!("saved network `{name}` not found"));
        }
        cur.auto_connect_profile = Some(name.to_string());
    } else {
        // The boot-time task depends on the auto-connect target, so it goes away with it.
        if cur.boot_connect {
            let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
            let was_registered = cur.boot_task_action.is_some();
            boot_task_blocking(move || {
                boot_task::remove(&cfg, was_registered)
            })
            .await?;
            cur.boot_connect = false;
            cur.boot_task_action = None;
        }
        cur.auto_connect_profile = None;
    }
    // A different target network may need a different boot task (e.g. TUN mode).
    if cur.boot_connect {
        let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
        easytier::ensure_binaries(&cfg).await.map_err(|e| e.to_string())?;
        let snapshot = cur.clone();
        let key =
            boot_task_blocking(move || boot_task::ensure_registered(&cfg, &snapshot)).await?;
        cur.boot_task_action = Some(key);
    }
    save_app_settings(&cur)?;
    Ok(cur)
}

/// Windows: turns the boot-time task on or off. Enabling asks for administrator
/// rights once (UAC) so Task Scheduler can run the mesh daemon before sign-in.
#[tauri::command]
async fn set_boot_connect(enabled: bool) -> Result<AppSettings, String> {
    let mut cur = load_app_settings();
    if !cur.boot_connect_available {
        return Err("the startup task is only available on Windows".into());
    }
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    if enabled {
        if cur.auto_connect_profile.is_none() {
            return Err(boot_task::ERR_NEED_AUTO_CONNECT.into());
        }
        easytier::ensure_binaries(&cfg).await.map_err(|e| e.to_string())?;
        let snapshot = cur.clone();
        let key =
            boot_task_blocking(move || boot_task::ensure_registered(&cfg, &snapshot)).await?;
        cur.boot_connect = true;
        cur.boot_task_action = Some(key);
    } else {
        let was_registered = cur.boot_task_action.is_some();
        boot_task_blocking(move || {
                boot_task::remove(&cfg, was_registered)
            })
            .await?;
        cur.boot_connect = false;
        cur.boot_task_action = None;
    }
    save_app_settings(&cur)?;
    Ok(cur)
}

/// Applies the "auto-connect on launch" setting: if a target saved network is
/// configured and the isolated mesh daemon is NOT already running, switches to
/// that profile and starts the daemon (mirrors the manual profile switch flow,
/// including port-forward restore). Never interrupts a running daemon.
async fn startup_auto_connect() -> Result<(), String> {
    let settings = load_app_settings();
    let outcome = connect_on_launch(&settings).await;
    sync_boot_task(&settings).await;
    outcome
}

/// Keeps the boot-time task aligned with the saved settings: its config file always
/// follows the target network, and the task is re-registered only when its launch
/// line changed (which asks for administrator rights once).
async fn sync_boot_task(settings: &AppSettings) {
    if !settings.boot_connect {
        return;
    }
    let Ok(cfg) = TetherConfig::load_or_default() else {
        return;
    };
    let snapshot = settings.clone();
    let key = match boot_task_blocking(move || boot_task::ensure_registered(&cfg, &snapshot)).await
    {
        Ok(key) => key,
        Err(_) => return,
    };
    if settings.boot_task_action.as_deref() != Some(key.as_str()) {
        let mut updated = settings.clone();
        updated.boot_task_action = Some(key);
        let _ = save_app_settings(&updated);
    }
}

async fn connect_on_launch(settings: &AppSettings) -> Result<(), String> {
    let Some(raw_name) = settings.auto_connect_profile.clone() else {
        return Ok(());
    };
    let name = raw_name.trim().to_string();
    if name.is_empty() {
        return Ok(());
    }

    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let target = cfg.switch_profile(&name).map_err(|e| e.to_string())?;

    // Leave an already-running daemon untouched (e.g. tray-resident or CLI-started).
    let status = easytier::query_node_status_async(&cfg).await;
    if status.running {
        // A daemon outside our pid file is the boot-time task's instance. It has no
        // port-forwards yet because those are applied at runtime, so restore them.
        if easytier::read_managed_pid(&cfg).is_none() {
            let _ = easytier::restore_saved_forwards(&cfg).await;
        }
        return Ok(());
    }

    cfg.save().map_err(|e| e.to_string())?;
    let pid = easytier::start_mesh_daemon(&cfg, target.no_tun)
        .await
        .map_err(|e| e.to_string())?;
    let _ = easytier::restore_saved_forwards(&cfg).await;
    eprintln!(
        "Startup auto-connect: joined saved network `{}` (PID {pid})",
        target.network_name
    );
    Ok(())
}

fn parse_semver_tuple(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v');
    let mut parts = clean.split('.').map(|s| {
        s.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn arch_match_tokens(arch: &str) -> &'static [&'static str] {
    match arch {
        "aarch64" => &["aarch64", "arm64"],
        "x86_64" => &["amd64", "x86_64", "x64"],
        _ => &["amd64", "x86_64", "x64"],
    }
}

fn pick_release_asset<'a>(
    assets: &'a [serde_json::Value],
    os: &str,
    arch: &str,
) -> Option<&'a serde_json::Value> {
    let preferred_exts: &[&str] = match os {
        "macos" => &[".dmg"],
        "windows" => &[".msi", ".exe"],
        _ => &[".AppImage", ".deb"],
    };
    let arch_tokens = arch_match_tokens(arch);

    for ext in preferred_exts {
        if let Some(asset) = assets.iter().find(|a| {
            let n = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let lower = n.to_ascii_lowercase();
            n.ends_with(ext) && arch_tokens.iter().any(|tok| lower.contains(tok))
        }) {
            return Some(asset);
        }
    }
    for ext in preferred_exts {
        if let Some(asset) = assets.iter().find(|a| {
            let n = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            n.ends_with(ext)
        }) {
            return Some(asset);
        }
    }
    None
}

#[tauri::command]
async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("TetherDesk-Updater/0.2")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(GITHUB_LATEST_API)
        .send()
        .await
        .map_err(|e| format!("Network error checking GitHub Releases: {e}"))?;

    if resp.status().as_u16() == 404 {
        return Ok(UpdateCheckResult {
            current_version: current.clone(),
            latest_version: current,
            has_update: false,
            release_url: GITHUB_RELEASES_URL.to_string(),
            download_url: None,
            asset_name: None,
            asset_sha256: None,
            notes: Some("No published GitHub Release yet (build may still be in progress).".into()),
        });
    }

    let json: serde_json::Value = resp
        .error_for_status()
        .map_err(|e| format!("GitHub Releases API error: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&current)
        .to_string();
    let release_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(GITHUB_RELEASES_URL)
        .to_string();
    let notes = json
        .get("body")
        .and_then(|v| v.as_str())
        .map(|s| s.chars().take(400).collect::<String>());

    let assets = json
        .get("assets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let picked = pick_release_asset(&assets, std::env::consts::OS, std::env::consts::ARCH);

    let download_url = picked
        .and_then(|a| a.get("browser_download_url"))
        .and_then(|v| v.as_str())
        .map(String::from);
    let asset_name = picked
        .and_then(|a| a.get("name"))
        .and_then(|v| v.as_str())
        .map(String::from);
    let asset_sha256 = picked
        .and_then(|a| a.get("digest"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.strip_prefix("sha256:"))
        .map(str::to_ascii_lowercase);

    let has_update = parse_semver_tuple(&tag) > parse_semver_tuple(&current);

    Ok(UpdateCheckResult {
        current_version: current,
        latest_version: tag.trim_start_matches('v').to_string(),
        has_update,
        release_url,
        download_url,
        asset_name,
        asset_sha256,
        notes,
    })
}

async fn download_official_asset(
    url: &str,
    default_name: &str,
    expected_sha256: Option<&str>,
) -> Result<PathBuf, String> {
    let dl_dir = dirs::download_dir()
        .or_else(dirs::home_dir)
        .ok_or_else(|| "Cannot determine Downloads folder".to_string())?;
    std::fs::create_dir_all(&dl_dir).map_err(|e| e.to_string())?;
    let fname = url
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(default_name);
    let target_path = dl_dir.join(fname);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .user_agent("TetherDesk-Updater/0.2")
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    if let Some(expected) = expected_sha256.filter(|s| !s.trim().is_empty()) {
        tether_core::verify_sha256_hex(&bytes, expected).map_err(|e| e.to_string())?;
    } else {
        // Best-effort check for sidecar `.sha256` file if GitHub API digest wasn't provided.
        if let Ok(resp) = client.get(format!("{url}.sha256")).send().await {
            if resp.status().is_success() {
                if let Ok(txt) = resp.text().await {
                    if let Some(hash_tok) = txt.split_whitespace().next() {
                        if hash_tok.len() == 64 {
                            tether_core::verify_sha256_hex(&bytes, hash_tok)
                                .map_err(|e| e.to_string())?;
                        }
                    }
                }
            }
        }
    }

    std::fs::write(&target_path, &bytes).map_err(|e| e.to_string())?;
    Ok(target_path)
}

#[tauri::command]
async fn perform_update(
    download_url: Option<String>,
    release_url: String,
    expected_sha256: Option<String>,
) -> Result<String, String> {
    if let Some(url) = download_url {
        if !url.starts_with(&format!("https://github.com/{GITHUB_REPO}/")) {
            return Err("Refusing non-official update URL".into());
        }
        let sha_ref = expected_sha256.as_deref();
        if cfg!(target_os = "macos") && url.ends_with(".dmg") {
            let target_path =
                download_official_asset(&url, "TetherDesk-update.dmg", sha_ref).await?;
            let _ = StdCommand::new("open").arg(&target_path).spawn();
            return Ok(format!(
                "Downloaded, SHA-256 verified, and opened {}",
                target_path.display()
            ));
        }
        if cfg!(target_os = "linux") && (url.ends_with(".AppImage") || url.ends_with(".deb")) {
            let fallback = if url.ends_with(".deb") {
                "TetherDesk-update.deb"
            } else {
                "TetherDesk-update.AppImage"
            };
            let target_path = download_official_asset(&url, fallback, sha_ref).await?;
            #[cfg(unix)]
            if url.ends_with(".AppImage") {
                use std::os::unix::fs::PermissionsExt;
                let _ =
                    std::fs::set_permissions(&target_path, std::fs::Permissions::from_mode(0o755));
            }
            if let Some(parent) = target_path.parent() {
                let _ = spawn_detached("xdg-open", &[&parent.to_string_lossy()]);
            }
            return Ok(format!(
                "Downloaded & SHA-256 verified installer at {}",
                target_path.display()
            ));
        }
        if cfg!(target_os = "windows") && (url.ends_with(".msi") || url.ends_with(".exe")) {
            let fallback = if url.ends_with(".msi") {
                "TetherDesk-update.msi"
            } else {
                "TetherDesk-update.exe"
            };
            let target_path = download_official_asset(&url, fallback, sha_ref).await?;
            let _ = StdCommand::new("cmd")
                .args(["/C", "start", "", &target_path.to_string_lossy()])
                .spawn();
            return Ok(format!(
                "Downloaded, SHA-256 verified, and launched {}",
                target_path.display()
            ));
        }
        open_external_url(url)?;
        return Ok("Opened official installer download in browser".into());
    }

    open_external_url(release_url)?;
    Ok("Opened GitHub Releases page".into())
}

#[tauri::command]
async fn open_device_ide(
    ssh_alias: String,
    hostname: String,
    ide_kind: String,
    remote_dir: Option<String>,
) -> Result<String, String> {
    let kind =
        IdeKind::parse_str(&ide_kind).ok_or_else(|| format!("Unsupported IDE `{ide_kind}`"))?;
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let node = easytier::query_node_status_async(&cfg).await;
    if node.running {
        if let Ok(devices) =
            easytier::inspect_mesh_devices(&cfg, &node, Duration::from_millis(650)).await
        {
            let entries: Vec<SshHostEntry> = devices
                .iter()
                .filter(|d| !d.is_local && !d.ipv4.is_empty())
                .map(|d| SshHostEntry {
                    alias: d.ssh_alias.clone(),
                    hostname_ip: d.ssh_host.clone(),
                    user: cfg
                        .device_pref(&d.hostname)
                        .and_then(|p| p.ssh_user.clone()),
                    port: d.ssh_port,
                })
                .collect();
            if let Ok(path) = ssh::default_ssh_config_path() {
                let _ = ssh::sync_ssh_config(&path, &entries);
            }
        }
    }
    let dir = remote_dir.filter(|s| !s.trim().is_empty()).or_else(|| {
        cfg.device_pref(&hostname)
            .and_then(|p| p.remote_dir.clone())
    });
    ide::launch_ide_remote_ssh(kind, &ssh_alias, dir.as_deref()).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
struct SaveDevicePrefReq {
    hostname: String,
    display_label: Option<String>,
    ssh_user: Option<String>,
    remote_dir: Option<String>,
}

#[tauri::command]
async fn save_device_pref(req: SaveDevicePrefReq) -> Result<DevicePreference, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let pref = DevicePreference {
        display_label: req.display_label,
        ssh_user: req.ssh_user,
        remote_dir: req.remote_dir,
    };
    cfg.set_device_pref(&req.hostname, pref);
    cfg.save().map_err(|e| e.to_string())?;

    // Immediately re-sync ~/.ssh/config so the saved SSH username takes effect right away.
    let node = easytier::query_node_status_async(&cfg).await;
    if node.running {
        if let Ok(devices) =
            easytier::inspect_mesh_devices(&cfg, &node, Duration::from_millis(650)).await
        {
            let entries: Vec<SshHostEntry> = devices
                .iter()
                .filter(|d| !d.is_local && !d.ipv4.is_empty())
                .map(|d| SshHostEntry {
                    alias: d.ssh_alias.clone(),
                    hostname_ip: d.ssh_host.clone(),
                    user: cfg
                        .device_pref(&d.hostname)
                        .and_then(|p| p.ssh_user.clone()),
                    port: d.ssh_port,
                })
                .collect();
            if let Ok(path) = ssh::default_ssh_config_path() {
                let _ = ssh::sync_ssh_config(&path, &entries);
            }
        }
    }

    Ok(cfg.device_pref(&req.hostname).cloned().unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize)]
struct AddCustomForwardReq {
    label: String,
    remote_host: String,
    remote_ip: String,
    remote_port: u16,
    local_port: Option<u16>,
}

#[tauri::command]
async fn add_custom_forward(req: AddCustomForwardReq) -> Result<ActiveForwardView, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let cfg_clone = cfg.clone();
    let rip = req.remote_ip.clone();
    let rport = req.remote_port;
    let lport = req.local_port;
    let (local_bind, actual_local_port) = tokio::task::spawn_blocking(move || {
        easytier::add_custom_port_forward(&cfg_clone, &rip, rport, lport)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;

    let clean_label = if req.label.trim().is_empty() {
        format!("{}:{}", req.remote_host, req.remote_port)
    } else {
        req.label.trim().to_string()
    };

    if let Some(net) = cfg.network.as_mut() {
        net.custom_forwards.retain(|r| {
            !(r.remote_ip == req.remote_ip && r.remote_port == req.remote_port)
                && r.local_port != actual_local_port
        });
        net.custom_forwards.push(SavedForwardRule {
            label: clean_label.clone(),
            remote_host: req.remote_host.clone(),
            remote_ip: req.remote_ip.clone(),
            remote_port: req.remote_port,
            local_port: actual_local_port,
        });
        cfg.upsert_active_profile();
        cfg.save().map_err(|e| e.to_string())?;
    }

    Ok(ActiveForwardView {
        label: clean_label,
        remote_host: req.remote_host,
        remote_ip: req.remote_ip,
        remote_port: req.remote_port,
        local_bind,
        local_port: actual_local_port,
        active: true,
    })
}

#[tauri::command]
async fn remove_custom_forward(bind_addr: String, local_port: u16) -> Result<bool, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let cfg_clone = cfg.clone();
    let bind_clone = bind_addr.clone();
    let _ = tokio::task::spawn_blocking(move || {
        easytier::remove_port_forward(&cfg_clone, "tcp", &bind_clone, None)
    })
    .await;

    if let Some(net) = cfg.network.as_mut() {
        net.custom_forwards.retain(|r| r.local_port != local_port);
        cfg.upsert_active_profile();
        cfg.save().map_err(|e| e.to_string())?;
    }
    Ok(true)
}

#[tauri::command]
async fn switch_profile(network_name: String) -> Result<String, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let target = cfg
        .switch_profile(&network_name)
        .map_err(|e| e.to_string())?;
    cfg.save().map_err(|e| e.to_string())?;
    let pid = easytier::start_mesh_daemon(&cfg, target.no_tun)
        .await
        .map_err(|e| e.to_string())?;
    let _ = easytier::restore_saved_forwards(&cfg).await;
    Ok(format!("Switched to {} (PID {pid})", target.network_name))
}

#[tauri::command]
async fn delete_profile(network_name: String) -> Result<bool, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let was_active = cfg
        .network
        .as_ref()
        .map(|n| n.network_name == network_name)
        .unwrap_or(false);
    let removed = cfg.delete_profile(&network_name);
    if removed {
        // The deleted network may be the auto-connect (and boot-time) target.
        let mut settings = load_app_settings();
        if settings.auto_connect_profile.as_deref() == Some(network_name.as_str()) {
            if settings.boot_connect {
                let cfg_for_task = cfg.clone();
                let was_registered = settings.boot_task_action.is_some();
                boot_task_blocking(move || {
                    boot_task::remove(&cfg_for_task, was_registered)
                })
                .await?;
                settings.boot_connect = false;
                settings.boot_task_action = None;
            }
            settings.auto_connect_profile = None;
            save_app_settings(&settings).map_err(|e| e.to_string())?;
        }
        cfg.save().map_err(|e| e.to_string())?;
        if was_active {
            let _ = easytier::stop_mesh_daemon(&cfg);
        }
    }
    Ok(removed)
}

#[derive(Debug, Clone, Deserialize)]
struct UpdatePrivatePeersReq {
    custom_peers: Vec<String>,
    private_only: bool,
}

#[tauri::command]
async fn update_private_peers(req: UpdatePrivatePeersReq) -> Result<String, String> {
    let mut cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let clean: Vec<String> = req
        .custom_peers
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if req.private_only && clean.is_empty() {
        return Err("Private-only mode requires at least one custom node URI.".into());
    }
    let net = cfg
        .network
        .as_mut()
        .ok_or_else(|| "No active mesh network configured yet.".to_string())?;
    net.custom_peers = clean;
    net.private_only = req.private_only;
    let total = net.effective_peers().len();
    cfg.upsert_active_profile();
    cfg.save().map_err(|e| e.to_string())?;
    let reloaded = easytier::reload_mesh_daemon_if_running(&cfg)
        .await
        .map_err(|e| e.to_string())?;
    Ok(match reloaded {
        Some(pid) => format!("Applied {total} node(s) and reloaded daemon (PID {pid})"),
        None => format!("Saved {total} node(s)"),
    })
}

#[tauri::command]
fn render_qr_svg(content: String) -> Result<String, String> {
    token::render_qr_svg(&content).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Serialize)]
struct KernelInfoRes {
    version: Option<String>,
    binary_path: Option<String>,
    log_path: String,
    latency_first: bool,
    enable_kcp_proxy: bool,
    no_tun: bool,
    logs: String,
}

#[tauri::command]
async fn get_kernel_info(lines: Option<usize>) -> Result<KernelInfoRes, String> {
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let line_count = lines.unwrap_or(100);
    tokio::task::spawn_blocking(move || {
        let bins = easytier::find_binaries(&cfg);
        let logs = easytier::read_kernel_log_tail(&cfg, line_count);
        let net = cfg.network.as_ref();
        KernelInfoRes {
            version: bins.as_ref().and_then(|b| b.version.clone()),
            binary_path: bins.as_ref().map(|b| b.core.display().to_string()),
            log_path: cfg.log_dir().join("easytier.log").display().to_string(),
            latency_first: net.map(|n| n.latency_first).unwrap_or(true),
            enable_kcp_proxy: net.map(|n| n.enable_kcp_proxy).unwrap_or(true),
            no_tun: net.map(|n| n.no_tun).unwrap_or(false),
            logs,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn upgrade_easytier_core() -> Result<String, String> {
    let cfg = TetherConfig::load_or_default().map_err(|e| e.to_string())?;
    let (bins, reloaded) = easytier::upgrade_official_binaries(&cfg)
        .await
        .map_err(|e| e.to_string())?;
    let ver = bins.version.unwrap_or_else(|| "latest".into());
    Ok(match reloaded {
        Some(pid) => format!("Updated EasyTier to {ver} and reloaded daemon (PID {pid})"),
        None => format!("Updated EasyTier to {ver}"),
    })
}

#[tauri::command]
fn get_pending_deeplink(state: State<'_, AppState>) -> Option<String> {
    let mut slot = state
        .pending_deeplink
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    slot.take()
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let allowed = url.starts_with("https://github.com/1PengYuyan1/TetherDesk")
        || url.starts_with("http://127.0.0.1:");
    if !allowed {
        return Err(
            "Only official TetherDesk GitHub URLs or local 127.0.0.1 forwarded ports are permitted"
                .into(),
        );
    }
    #[cfg(target_os = "macos")]
    {
        StdCommand::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        spawn_detached("xdg-open", &[&url]).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        StdCommand::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
struct PlatformInfo {
    os: String,
    custom_titlebar: bool,
}

#[tauri::command]
fn get_platform_info() -> PlatformInfo {
    PlatformInfo {
        os: std::env::consts::OS.to_string(),
        custom_titlebar: cfg!(target_os = "linux"),
    }
}

#[tauri::command]
fn window_minimize(window: WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_toggle_maximize(window: WebviewWindow) -> Result<bool, String> {
    let maximized = window.is_maximized().map_err(|e| e.to_string())?;
    if maximized {
        window.unmaximize().map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        window.maximize().map_err(|e| e.to_string())?;
        Ok(true)
    }
}

#[tauri::command]
fn window_close(window: WebviewWindow, state: State<'_, AppState>) -> Result<(), String> {
    if state.tray_available.load(Ordering::Relaxed) {
        window.hide().map_err(|e| e.to_string())
    } else {
        window.close().map_err(|e| e.to_string())
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Open TetherDesk", true, None::<&str>)?;
    let stop_assist_item = MenuItem::with_id(
        app,
        "stop_assist",
        "End Active Remote Assist",
        true,
        None::<&str>,
    )?;
    let stop_mesh_item = MenuItem::with_id(
        app,
        "stop_mesh",
        "Stop Isolated Mesh Daemon",
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit TetherDesk", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&show_item, &stop_assist_item, &stop_mesh_item, &quit_item],
    )?;

    let mut tray_builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("TetherDesk — Encrypted P2P Mesh & Direct RustDesk")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "stop_assist" => {
                app.state::<AppState>().teardown_assist();
            }
            "stop_mesh" => {
                if let Ok(cfg) = TetherConfig::load_or_default() {
                    let _ = easytier::stop_mesh_daemon(&cfg);
                }
            }
            "quit" => {
                app.state::<AppState>().teardown_assist();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray_builder = tray_builder.icon(icon.clone());
    }
    let _tray = tray_builder.build(app)?;
    Ok(())
}

pub fn run() {
    // Lets every stop/switch/reload flow also end a boot-time (SYSTEM) mesh daemon.
    boot_task::install_stop_hook();
    let initial_deeplink = std::env::args()
        .skip(1)
        .find(|a| a.starts_with("tether://"));
    let app_state = AppState {
        assist: Mutex::new(None),
        pending_deeplink: Mutex::new(initial_deeplink),
        ide_cache: Mutex::new(None),
        tray_available: AtomicBool::new(false),
    };

    let app = tauri::Builder::default()
        .manage(app_state)
        .setup(|app| {
            match setup_tray(app) {
                Ok(()) => {
                    app.state::<AppState>()
                        .tray_available
                        .store(true, Ordering::Relaxed);
                }
                Err(err) => {
                    eprintln!(
                        "Warning: system tray unavailable ({err}); continuing with main window only"
                    );
                }
            }

            // On Linux/GTK, disable the heavy native grey titlebar so TetherDesk renders
            // the unified Apple dark frosted-glass frameless chrome (macOS keeps native Overlay).
            #[cfg(target_os = "linux")]
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_decorations(false);
            }

            show_main_window(app.handle());

            // Auto-connect to the user-selected saved network on launch.
            // No-op when disabled, when the profile is missing, or when the mesh
            // daemon is already running (e.g. tray-resident session).
            tauri::async_runtime::spawn(async {
                if let Err(err) = startup_auto_connect().await {
                    eprintln!("Warning: startup auto-connect skipped ({err})");
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // Hide to system tray when tray is available; otherwise let the window close cleanly
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window
                    .app_handle()
                    .state::<AppState>()
                    .tray_available
                    .load(Ordering::Relaxed)
                {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            init_mesh,
            inspect_token,
            join_mesh,
            stop_mesh,
            open_device,
            open_device_ide,
            save_device_pref,
            add_custom_forward,
            remove_custom_forward,
            switch_profile,
            delete_profile,
            update_private_peers,
            render_qr_svg,
            get_kernel_info,
            upgrade_easytier_core,
            get_pending_deeplink,
            export_pack,
            start_assist_host,
            start_assist_join,
            stop_assist,
            run_doctor,
            apply_doctor_fix,
            refresh_peers,
            get_settings,
            update_settings,
            set_auto_connect,
            set_boot_connect,
            check_for_updates,
            perform_update,
            open_external_url,
            get_platform_info,
            window_minimize,
            window_toggle_maximize,
            window_close,
        ])
        .build(tauri::generate_context!())
        .expect("error while building TetherDesk Tauri application");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            app_handle.state::<AppState>().teardown_assist();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_linux_ssh_terminal_by_priority() {
        let res = select_linux_terminal_command("tether-dev", |b| {
            b == "ptyxis" || b == "x-terminal-emulator"
        })
        .expect("should pick ptyxis over x-terminal-emulator");
        assert_eq!(res.0, "ptyxis");
        assert_eq!(res.1, vec!["--", "ssh", "tether-dev"]);

        let gnome = select_linux_terminal_command("tether-dev", |b| b == "gnome-terminal")
            .expect("should pick gnome-terminal");
        assert_eq!(gnome.0, "gnome-terminal");
        assert_eq!(gnome.1, vec!["--", "ssh", "tether-dev"]);

        let kitty = select_linux_terminal_command("tether-dev", |b| b == "kitty")
            .expect("should pick kitty");
        assert_eq!(kitty.0, "kitty");
        assert_eq!(kitty.1, vec!["ssh", "tether-dev"]);

        assert!(select_linux_terminal_command("tether-dev", |_| false).is_none());
    }

    #[test]
    fn picks_linux_appimage_and_deb_assets_for_arch() {
        let assets = vec![
            serde_json::json!({
                "name": "TetherDesk_0.3.0_amd64.deb",
                "browser_download_url": "https://github.com/1PengYuyan1/TetherDesk/releases/download/v0.3.0/TetherDesk_0.3.0_amd64.deb"
            }),
            serde_json::json!({
                "name": "TetherDesk_0.3.0_amd64.AppImage",
                "browser_download_url": "https://github.com/1PengYuyan1/TetherDesk/releases/download/v0.3.0/TetherDesk_0.3.0_amd64.AppImage"
            }),
        ];
        let picked = pick_release_asset(&assets, "linux", "x86_64").unwrap();
        assert_eq!(picked["name"], "TetherDesk_0.3.0_amd64.AppImage");

        let deb_only = vec![assets[0].clone()];
        let picked_deb = pick_release_asset(&deb_only, "linux", "x86_64").unwrap();
        assert_eq!(picked_deb["name"], "TetherDesk_0.3.0_amd64.deb");
    }

    #[test]
    fn renders_linux_autostart_desktop_entry() {
        let entry = render_linux_autostart_desktop("/home/ubuntu/.local/bin/tether-desktop");
        assert!(entry.contains("Exec=/home/ubuntu/.local/bin/tether-desktop"));
        assert!(entry.contains("Icon=tetherdesk"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }

    #[test]
    fn compares_semver_tuples() {
        assert!(parse_semver_tuple("v0.3.0") > parse_semver_tuple("0.2.0"));
        assert_eq!(parse_semver_tuple("v0.2.0"), parse_semver_tuple("0.2.0"));
    }

    #[test]
    fn deserializes_legacy_settings_with_default_theme() {
        let legacy = r#"{
            "language": "zh",
            "auto_update": true,
            "autostart": false,
            "version": "0.2.1",
            "releases_url": "https://github.com/1PengYuyan1/TetherDesk/releases"
        }"#;
        let parsed: AppSettings = serde_json::from_str(legacy).expect("legacy json should parse");
        assert_eq!(parsed.theme, DEFAULT_THEME);
        assert!(is_valid_theme("aurora-midnight"));
        assert!(!is_valid_theme("unknown-theme"));
    }

    #[test]
    fn detects_system_language_from_posix_locale_vars() {
        assert_eq!(
            detect_language_from_locale_vars(None, None, None, Some("zh_CN.UTF-8")),
            "zh"
        );
        assert_eq!(
            detect_language_from_locale_vars(None, None, Some("zh_TW:en_US"), Some("en_US.UTF-8")),
            "zh"
        );
        assert_eq!(
            detect_language_from_locale_vars(Some("en_US.UTF-8"), None, None, Some("zh_CN.UTF-8")),
            "en"
        );
        assert_eq!(
            detect_language_from_locale_vars(None, None, None, Some("C.UTF-8")),
            "en"
        );
        assert_eq!(
            detect_language_from_locale_vars(None, None, None, Some("de_DE.UTF-8")),
            "en"
        );
        assert_eq!(
            detect_language_from_locale_vars(None, None, None, None),
            "auto"
        );
    }

    #[test]
    fn validates_ssh_targets_against_injection() {
        assert!(is_safe_ssh_target("tether-ubuntu-pc"));
        assert!(is_safe_ssh_target("ubuntu@10.127.42.2"));
        assert!(!is_safe_ssh_target(""));
        assert!(!is_safe_ssh_target("-oProxyCommand=evil"));
        assert!(!is_safe_ssh_target("host; rm -rf /"));
        assert!(!is_safe_ssh_target("host$(whoami)"));
        assert!(!is_safe_ssh_target("host\" & calc"));
    }
}
