//! Boot-time mesh (Windows): keeps the isolated EasyTier network up from power-on,
//! before any user signs in, through a Task Scheduler task that runs `easytier-core`
//! as SYSTEM. Other platforms get the no-op variants at the bottom of this file.
//!
//! The task only launches the already installed `easytier-core` with a config file
//! kept in sync with the user's "auto-connect on launch" target network.

#[cfg(windows)]
mod imp {
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{Duration, Instant};

    use tether_core::config::TetherConfig;
    use tether_core::easytier;

    use crate::AppSettings;

    pub const TASK_NAME: &str = "TetherDeskBootMesh";
    /// Returned when the user dismisses the Windows administrator (UAC) prompt.
    pub const ERR_UAC_CANCELLED: &str = "BOOT_TASK_UAC_CANCELLED";
    /// Returned when the boot task is enabled without an auto-connect target network.
    pub const ERR_NEED_AUTO_CONNECT: &str = "BOOT_TASK_NEED_AUTO_CONNECT";

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn schtasks_path() -> PathBuf {
        let root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        root.join("System32").join("schtasks.exe")
    }

    fn schtasks(args: &[&str]) -> bool {
        use std::os::windows::process::CommandExt;
        Command::new(schtasks_path())
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
    }

    fn task_exists() -> bool {
        schtasks(&["/Query", "/TN", TASK_NAME])
    }

    /// Waits until the isolated RPC portal stops answering (or `max` elapses).
    fn wait_portal_down(cfg: &TetherConfig, max: Duration) -> bool {
        let start = Instant::now();
        while easytier::rpc_portal_reachable(cfg) {
            if start.elapsed() >= max {
                return false;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        true
    }

    /// Runs `schtasks.exe <args>` with administrator rights through the Windows
    /// `runas` verb (one UAC prompt). Returns false when the prompt is declined.
    fn run_elevated(args: &str) -> bool {
        use std::ffi::c_void;
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut c_void,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> *mut c_void;
        }
        let op: Vec<u16> = "runas\0".encode_utf16().collect();
        let file: Vec<u16> = format!("{}\0", schtasks_path().display()).encode_utf16().collect();
        let params: Vec<u16> = format!("{args}\0").encode_utf16().collect();
        // SAFETY: plain Win32 call with NUL-terminated UTF-16 strings; blocks until
        // the UAC prompt is answered. A return value > 32 means the process launched.
        let ret = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                params.as_ptr(),
                std::ptr::null(),
                1,
            )
        };
        (ret as usize) > 32
    }

    fn boot_config_path(cfg: &TetherConfig) -> PathBuf {
        cfg.run_dir().join("boot-easytier.toml")
    }

    fn task_xml_path(cfg: &TetherConfig) -> PathBuf {
        cfg.run_dir().join("boot-task.xml")
    }

    /// Config for the daemon the boot task runs: always the auto-connect target network.
    fn render_target_toml(cfg: &TetherConfig, target: &str) -> Result<String, String> {
        let mut scoped = cfg.clone();
        scoped.switch_profile(target).map_err(|e| e.to_string())?;
        scoped.render_easytier_toml().map_err(|e| e.to_string())
    }

    fn target_no_tun(cfg: &TetherConfig, target: &str) -> Result<bool, String> {
        let mut scoped = cfg.clone();
        let profile = scoped.switch_profile(target).map_err(|e| e.to_string())?;
        Ok(profile.no_tun)
    }

    struct BootAction {
        command: String,
        arguments: String,
        working_dir: String,
    }

    impl BootAction {
        fn key(&self) -> String {
            format!("{}|{}|{}", self.command, self.arguments, self.working_dir)
        }
    }

    fn boot_action(cfg: &TetherConfig, core: &Path, no_tun: bool) -> BootAction {
        let mut arguments = format!(
            "-c \"{}\" --rpc-portal {}",
            boot_config_path(cfg).display(),
            cfg.rpc_portal()
        );
        if no_tun {
            arguments.push_str(" --no-tun");
        }
        arguments.push_str(&format!(" --file-log-dir \"{}\"", cfg.log_dir().display()));
        BootAction {
            command: core.display().to_string(),
            arguments,
            working_dir: cfg.bin_dir().display().to_string(),
        }
    }

    fn xml_escape(raw: &str) -> String {
        raw.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// Task Scheduler definition: at startup (after a short delay), as SYSTEM,
    /// with no execution time limit, so the daemon keeps running until stopped.
    fn render_task_xml(action: &BootAction) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>TetherDesk</Author>
    <Description>Keeps the TetherDesk network connected from power-on, before any user signs in.</Description>
  </RegistrationInfo>
  <Triggers>
    <BootTrigger>
      <Enabled>true</Enabled>
      <Delay>PT30S</Delay>
    </BootTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>S-1-5-18</UserId>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
    <RestartOnFailure>
      <Interval>PT1M</Interval>
      <Count>999</Count>
    </RestartOnFailure>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{}</Command>
      <Arguments>{}</Arguments>
      <WorkingDirectory>{}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#,
            xml_escape(&action.command),
            xml_escape(&action.arguments),
            xml_escape(&action.working_dir)
        )
    }

    fn write_task_xml(cfg: &TetherConfig, action: &BootAction) -> Result<(), String> {
        let xml = render_task_xml(action);
        let mut bytes: Vec<u8> = vec![0xFF, 0xFE];
        for unit in xml.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        std::fs::write(task_xml_path(cfg), bytes).map_err(|e| e.to_string())
    }

    /// Lets `stop_mesh_daemon` end a daemon started by the boot task (it has no pid file).
    pub fn install_stop_hook() {
        easytier::set_foreign_daemon_stop_hook(Box::new(|cfg| {
            let registered = crate::read_settings_file()
                .map(|s| s.boot_task_action.is_some())
                .unwrap_or(false);
            end_task(cfg, registered)
        }));
    }

    /// Ends the boot task's running daemon. Returns true once the RPC portal is down.
    /// `maybe_registered` is the recorded state, used when the task cannot be queried.
    pub fn end_task(cfg: &TetherConfig, maybe_registered: bool) -> bool {
        if !easytier::rpc_portal_reachable(cfg) {
            return false;
        }
        if !task_exists() && !maybe_registered {
            return false;
        }
        // May be refused for a non-elevated process; fall back to an elevated run.
        schtasks(&["/End", "/TN", TASK_NAME]);
        if wait_portal_down(cfg, Duration::from_secs(3)) {
            return true;
        }
        if !run_elevated(&format!("/End /TN {TASK_NAME}")) {
            return false;
        }
        wait_portal_down(cfg, Duration::from_secs(10))
    }

    /// Rewrites the boot config when the target network's saved settings changed.
    pub fn refresh_config(cfg: &TetherConfig, settings: &AppSettings) {
        let Some(target) = settings.auto_connect_profile.as_deref() else {
            return;
        };
        if !settings.boot_connect {
            return;
        }
        let Ok(desired) = render_target_toml(cfg, target) else {
            return;
        };
        let path = boot_config_path(cfg);
        if std::fs::read_to_string(&path).unwrap_or_default() == desired {
            return;
        }
        let _ = std::fs::create_dir_all(cfg.run_dir());
        let _ = tether_core::config::atomic_write_private(&path, desired.as_bytes());
    }

    /// Makes sure the boot task exists and launches the current target network.
    /// Asks for administrator rights only when the task must be (re)created.
    /// Returns the action line that is now registered (store it as `boot_task_action`).
    pub fn ensure_registered(
        cfg: &TetherConfig,
        settings: &AppSettings,
    ) -> Result<String, String> {
        let Some(target) = settings.auto_connect_profile.clone() else {
            return Err("open auto-connect on launch first".into());
        };
        let _ = std::fs::create_dir_all(cfg.run_dir());
        let _ = std::fs::create_dir_all(cfg.log_dir());
        let desired_toml = render_target_toml(cfg, &target)?;
        tether_core::config::atomic_write_private(
            &boot_config_path(cfg),
            desired_toml.as_bytes(),
        )
        .map_err(|e| e.to_string())?;

        let bins = easytier::find_binaries(cfg)
            .ok_or_else(|| "easytier-core is not installed yet; open the network once first".to_string())?;
        let action = boot_action(cfg, &bins.core, target_no_tun(cfg, &target)?);
        let key = action.key();
        // Trust the recorded action line: a plain user may be unable to query the
        // task, so only a changed launch line triggers a (UAC-protected) re-register.
        let up_to_date = settings.boot_task_action.as_deref() == Some(key.as_str());
        if !up_to_date {
            write_task_xml(cfg, &action)?;
            let xml = task_xml_path(cfg);
            if !run_elevated(&format!(
                "/Create /TN {TASK_NAME} /XML \"{}\" /F",
                xml.display()
            )) {
                return Err(ERR_UAC_CANCELLED.into());
            }
            // The elevated process finishes shortly after the prompt is accepted.
            let start = Instant::now();
            while !task_exists() && start.elapsed() < Duration::from_secs(8) {
                std::thread::sleep(Duration::from_millis(250));
            }
            if !task_exists() {
                return Err(format!(
                    "Windows did not confirm the startup task `{TASK_NAME}`; open Task Scheduler to check"
                ));
            }
        }
        Ok(key)
    }

    /// Stops the boot daemon (if running) and deletes the boot task.
    /// `was_registered` is the recorded state, used when the task cannot be queried.
    pub fn remove(cfg: &TetherConfig, was_registered: bool) -> Result<(), String> {
        end_task(cfg, was_registered);
        if schtasks(&["/Delete", "/TN", TASK_NAME, "/F"]) {
            return Ok(());
        }
        if !was_registered && !task_exists() {
            return Ok(());
        }
        if !run_elevated(&format!("/Delete /TN {TASK_NAME} /F")) {
            return Err(ERR_UAC_CANCELLED.into());
        }
        let start = Instant::now();
        while task_exists() && start.elapsed() < Duration::from_secs(8) {
            std::thread::sleep(Duration::from_millis(250));
        }
        if task_exists() {
            return Err(format!(
                "Windows did not remove the startup task `{TASK_NAME}`; open Task Scheduler to check"
            ));
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use tether_core::config::TetherConfig;

    use crate::AppSettings;

    pub const TASK_NAME: &str = "TetherDeskBootMesh";
    pub const ERR_UAC_CANCELLED: &str = "BOOT_TASK_UAC_CANCELLED";
    /// Returned when the boot task is enabled without an auto-connect target network.
    pub const ERR_NEED_AUTO_CONNECT: &str = "BOOT_TASK_NEED_AUTO_CONNECT";

    pub fn install_stop_hook() {}

    pub fn end_task(_cfg: &TetherConfig, _maybe_registered: bool) -> bool {
        false
    }

    pub fn refresh_config(_cfg: &TetherConfig, _settings: &AppSettings) {}

    pub fn ensure_registered(
        _cfg: &TetherConfig,
        _settings: &AppSettings,
    ) -> Result<String, String> {
        Err("the startup task is only available on Windows".into())
    }

    pub fn remove(_cfg: &TetherConfig, _was_registered: bool) -> Result<(), String> {
        Ok(())
    }
}

pub use imp::{
    end_task, ensure_registered, install_stop_hook, refresh_config, remove, ERR_NEED_AUTO_CONNECT,
    ERR_UAC_CANCELLED, TASK_NAME,
};
