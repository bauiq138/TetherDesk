const invoke = window.__TAURI__?.core?.invoke;

const REPO_URL = "https://github.com/1PengYuyan1/TetherDesk";
const RELEASES_URL = "https://github.com/1PengYuyan1/TetherDesk/releases";

const I18N = {
  zh: {
    "brand.sub": "P2P 直连",
    "nav.mesh": "我的设备",
    "nav.assist": "临时协助",
    "nav.assistActive": "进行中",
    "nav.doctor": "网络体检",
    "nav.peers": "连接节点",
    "nav.settings": "设置",
    "status.offline": "未连接",
    "status.connected": "已连接",
    "status.onlineN": "在线 · {n} 台",
    "common.refresh": "刷新",
    "common.disconnect": "断开",
    "common.advanced": "高级选项",
    "common.auto": "自动",
    "common.close": "关闭",
    "common.copy": "复制",
    "common.copied": "已复制",
    "common.copyFail": "复制失败",
    "common.pinPlaceholder": "输入 6 位 PIN",
    "common.qrCode": "二维码",
    "mesh.title": "我的设备",
    "mesh.sub": "多台个人设备端到端加密直连",
    "spec.e2e": "端到端加密",
    "spec.zeroProxy": "零代理冲突",
    "spec.direct": "RustDesk + SSH 直连",
    "mesh.inviteBtn": "+ 邀请设备",
    "mesh.createTitle": "创建网络",
    "mesh.createDesc": "生成邀请码，供其他设备加入",
    "mesh.createBtn": "创建网络",
    "mesh.creating": "创建中…",
    "mesh.joinTitle": "加入网络",
    "mesh.joinDesc": "粘贴另一台设备的邀请码",
    "mesh.joinPlaceholder": "粘贴邀请码…",
    "mesh.joinBtn": "加入网络",
    "mesh.joining": "加入中…",
    "mesh.optName": "网络名称（可选）",
    "mesh.optIp": "固定 IP（可选）",
    "mesh.optCustomPeer": "私人节点 URI（可选）",
    "mesh.optPrivateOnly": "纯私网模式（禁用公共节点）",
    "mesh.optPin": "6 位 PIN 加密",
    "mesh.optNoTun": "零代理冲突模式（推荐）",
    "mesh.inviteReady": "邀请码已生成",
    "mesh.copyToken": "复制邀请码",
    "mesh.copyCmd": "复制终端命令",
    "mesh.waitingPeers": "本机已就绪，等待其他设备加入",
    "mesh.openDesktop": "远程桌面",
    "mesh.openSsh": "打开终端",
    "mesh.devicePrefsBtn": "SSH / 备注",
    "mesh.prefLabelPh": "设备备注（如：实验室 4090）",
    "mesh.prefUserPh": "SSH 用户名（如：ubuntu）",
    "mesh.prefDirPh": "默认远程目录（如：/home/ubuntu/code）",
    "mesh.prefSave": "保存并同步 SSH",
    "mesh.profilesLabel": "已保存网络：",
    "tunnels.title": "端口转发（Dev Tunnels）",
    "tunnels.sub": "免提权将远端 Jupyter / Web / Ollama / 数据库端口映射到本地 127.0.0.1",
    "tunnels.remotePortPh": "远端端口 (如 8888)",
    "tunnels.localPortPh": "本地端口 (自动)",
    "tunnels.labelPh": "标签 (如 Jupyter)",
    "tunnels.addBtn": "+ 添加映射",
    "tunnels.presets": "快捷预设：",
    "tunnels.empty": "暂无自定义端口转发，可在上方一键添加（重启自动恢复）",
    "tunnels.openWeb": "浏览器打开",
    "tunnels.remove": "移除",
    "kernel.title": "内核引擎与实时日志",
    "kernel.refreshLogs": "刷新日志",
    "kernel.upgradeBtn": "更新 EasyTier 内核",
    "kernel.upgrading": "更新中…",
    "kernel.emptyLogs": "点击「刷新日志」查看 EasyTier 内核输出",
    "peers.privateTitle": "自建私人节点 & 纯私网模式",
    "peers.privateDesc": "可添加自有 VPS EasyTier 节点（每行一条 URI），开启纯私网后不再连接公共节点",
    "peers.savePrivateBtn": "保存并重载",
    "peers.privateOnlyLabel": "纯私网模式（仅使用上方自定义节点，彻底禁用公共社区节点）",
    "mesh.rdOk": "远程桌面就绪",
    "mesh.rdOff": "未开 RustDesk",
    "mesh.sshOk": "SSH 就绪",
    "mesh.sshOff": "SSH 未开",
    "mesh.p2p": "直连",
    "mesh.relay": "中转",
    "mesh.sshKeyPrompt": "包含对方 SSH 公钥",
    "mesh.sshKeyAllow": "允许对方免密 SSH 登录本机",
    "assist.title": "临时协助",
    "assist.sub": "一次性直连，结束自动断开",
    "assist.endBtn": "结束协助",
    "assist.helperTag": "主控端",
    "assist.targetTag": "被控端",
    "assist.hostTitle": "协助他人",
    "assist.hostDesc": "生成一次性协助口令",
    "assist.hostBtn": "生成口令",
    "assist.hosting": "准备中…",
    "assist.joinTitle": "接受协助",
    "assist.joinDesc": "输入对方发来的口令",
    "assist.joinPlaceholder": "粘贴协助口令…",
    "assist.joinBtn": "接受协助",
    "assist.joining": "连接中…",
    "assist.optPort": "映射端口",
    "assist.optTtl": "自动过期时长",
    "assist.expiresIn": "剩余 {m} 分钟自动断开",
    "assist.readyHost": "协助通道已就绪",
    "assist.peerJoined": "对方已连上",
    "assist.peerWaiting": "等待对方输入口令…",
    "assist.copyToken": "复制口令",
    "assist.copyCmd": "复制终端命令",
    "assist.targetActive": "正在接受协助",
    "assist.targetActiveDesc": "点击右上角「结束协助」或退出软件即刻断开并还原配置。",
    "assist.scriptsSummary": "对方未安装软件？复制一键脚本",
    "doctor.title": "网络体检",
    "doctor.sub": "只读诊断直连、代理与硬编状态",
    "doctor.runBtn": "开始体检",
    "doctor.running": "体检中…",
    "doctor.rerunBtn": "重新体检",
    "doctor.empty": "点击「开始体检」检测网络与环境状态",
    "doctor.fixesTitle": "可修复项",
    "doctor.fixBtn": "修复",
    "doctor.yamlSummary": "代理软件放行规则（YAML）",
    "doctor.yamlHint": "不会自动修改你的代理配置，按需手动复制",
    "doctor.pass": "正常",
    "doctor.warn": "提示",
    "doctor.fail": "异常",
    "peers.title": "连接节点",
    "peers.sub": "自动优选，通常无需手动操作",
    "peers.probeBtn": "测速",
    "peers.applyBtn": "切换最优",
    "peers.colNode": "节点",
    "peers.colStatus": "状态",
    "peers.colRtt": "延迟",
    "peers.colNote": "说明",
    "peers.empty": "点击「测速」查看节点状态",
    "peers.alive": "可用",
    "peers.dead": "不可用",
    "peers.best": "优选主节点：",
    "settings.title": "设置",
    "settings.sub": "语言、自启动与版本更新",
    "settings.langTitle": "界面语言",
    "settings.langDesc": "切换中文或英文显示",
    "settings.autostartTitle": "开机自启动",
    "settings.autostartDesc": "登录系统时自动启动 TetherDesk",
    "settings.autoConnectTitle": "启动时自动连接网络",
    "settings.autoConnectDesc": "打开 TetherDesk 后自动连接所选的已保存网络；若守护进程已在运行则不干预",
    "settings.bgServiceTitle": "开机后台组网（无需登录）",
    "settings.bgServiceDesc": "将组网注册为系统服务：开机后无需登录即可自动连接上方所选网络（需管理员授权 UAC）",
    "settings.bgServiceOn": "后台服务运行中",
    "settings.bgServiceOff": "未开启",
    "settings.bgServiceEnabling": "安装中…",
    "toast.bgServiceOn": "已开启开机后台组网",
    "toast.bgServiceOff": "已关闭开机后台组网",
    "settings.autoConnectEmpty": "暂无已保存网络",
    "settings.autoUpdateTitle": "自动检查更新",
    "settings.autoUpdateDesc": "启动时自动检测 GitHub Releases 新版本",
    "settings.versionTitle": "版本与更新",
    "settings.updateIdle": "点击检查是否有新版本",
    "settings.checkBtn": "检查更新",
    "settings.checking": "检查中…",
    "settings.updateNowBtn": "立即更新",
    "settings.updating": "下载中…",
    "settings.latest": "已是最新版本 (v{v})",
    "settings.foundUpdate": "发现新版本 v{latest}（当前 v{cur}）",
    "settings.releasesDesc": "查看历史版本、更新日志与全平台安装包",
    "settings.openReleasesBtn": "打开 Releases ↗",
    "settings.themeTitle": "渐变主题",
    "settings.themeDesc": "macOS 液态玻璃与光影背景氛围",
    "theme.obsidianMist": "曜黑银雾",
    "theme.auroraMidnight": "极光深空",
    "theme.titaniumDusk": "钛金暮光",
    "theme.deepSequoia": "碧海幽蓝",
    "mac.dockSub": "Apple Logo · 60fps",
    "mac.showcaseSub": "60fps RGB 光影 · 液态玻璃",
    "mac.showcaseHint": "点击任意处或按 Esc 返回界面",
    "linux.themeDesc": "Linux 液态玻璃与光影背景氛围",
    "linux.dockSub": "Tux · 60fps",
    "linux.showcaseSub": "60fps RGB 光影 · Linux 液态玻璃",
    "toast.created": "网络已创建",
    "toast.joined": "已加入网络",
    "toast.stopped": "已断开连接",
    "toast.assistStarted": "协助口令已生成",
    "toast.assistJoined": "已接入协助通道",
    "toast.assistEnded": "协助已结束并清理",
    "toast.autostartOn": "已开启开机自启动",
    "toast.autostartOff": "已关闭开机自启动",
    "toast.autoConnectOn": "已开启启动自动连接",
    "toast.autoConnectOff": "已关闭启动自动连接",
    "toast.autoConnectNeedNet": "请先创建或保存一个网络",
    "toast.saved": "设置已保存",
    "toast.openingRd": "正在打开 RustDesk…",
    "toast.openingSsh": "正在打开终端…",
  },
  en: {
    "brand.sub": "Direct P2P",
    "nav.mesh": "Devices",
    "nav.assist": "Assist",
    "nav.assistActive": "Live",
    "nav.doctor": "Diagnostics",
    "nav.peers": "Relay Nodes",
    "nav.settings": "Settings",
    "status.offline": "Offline",
    "status.connected": "Connected",
    "status.onlineN": "Online · {n}",
    "common.refresh": "Refresh",
    "common.disconnect": "Disconnect",
    "common.advanced": "Advanced",
    "common.auto": "Auto",
    "common.close": "Close",
    "common.copy": "Copy",
    "common.copied": "Copied",
    "common.copyFail": "Copy failed",
    "common.pinPlaceholder": "6-digit PIN",
    "common.qrCode": "QR Code",
    "mesh.title": "Devices",
    "mesh.sub": "End-to-end encrypted P2P mesh",
    "spec.e2e": "End-to-End Encrypted",
    "spec.zeroProxy": "Zero Proxy Conflict",
    "spec.direct": "RustDesk + SSH Direct",
    "mesh.inviteBtn": "+ Invite",
    "mesh.createTitle": "Create Network",
    "mesh.createDesc": "Generate an invite code for your devices",
    "mesh.createBtn": "Create Network",
    "mesh.creating": "Creating…",
    "mesh.joinTitle": "Join Network",
    "mesh.joinDesc": "Paste an invite code from another device",
    "mesh.joinPlaceholder": "Paste invite code…",
    "mesh.joinBtn": "Join Network",
    "mesh.joining": "Joining…",
    "mesh.optName": "Network name (optional)",
    "mesh.optIp": "Fixed IP (optional)",
    "mesh.optCustomPeer": "Private node URI (optional)",
    "mesh.optPrivateOnly": "Private-only mode (disable public nodes)",
    "mesh.optPin": "6-digit PIN encryption",
    "mesh.optNoTun": "Zero-proxy-conflict mode (recommended)",
    "mesh.inviteReady": "Invite Code Ready",
    "mesh.copyToken": "Copy Code",
    "mesh.copyCmd": "Copy CLI Command",
    "mesh.waitingPeers": "Ready — waiting for other devices to join",
    "mesh.openDesktop": "Remote Desktop",
    "mesh.openSsh": "Terminal SSH",
    "mesh.devicePrefsBtn": "SSH / Note",
    "mesh.prefLabelPh": "Device note (e.g. Lab 4090)",
    "mesh.prefUserPh": "SSH username (e.g. ubuntu)",
    "mesh.prefDirPh": "Default remote folder (e.g. /home/ubuntu/code)",
    "mesh.prefSave": "Save & Sync SSH",
    "mesh.profilesLabel": "Saved Networks:",
    "tunnels.title": "Port Forwarding (Dev Tunnels)",
    "tunnels.sub": "Map remote Jupyter / Web / Ollama / DB ports to local 127.0.0.1 without sudo",
    "tunnels.remotePortPh": "Remote port (e.g. 8888)",
    "tunnels.localPortPh": "Local port (auto)",
    "tunnels.labelPh": "Label (e.g. Jupyter)",
    "tunnels.addBtn": "+ Add Tunnel",
    "tunnels.presets": "Quick Presets:",
    "tunnels.empty": "No custom port forwards yet — add one above (auto-restored on reconnect)",
    "tunnels.openWeb": "Open Web",
    "tunnels.remove": "Remove",
    "kernel.title": "Kernel Engine & Live Logs",
    "kernel.refreshLogs": "Refresh Logs",
    "kernel.upgradeBtn": "Upgrade EasyTier Core",
    "kernel.upgrading": "Upgrading…",
    "kernel.emptyLogs": "Click Refresh Logs to inspect live EasyTier output",
    "peers.privateTitle": "Custom Private Nodes & Private-Only Mode",
    "peers.privateDesc": "Add your own VPS EasyTier node URIs (one per line); Private-Only disables public relays",
    "peers.savePrivateBtn": "Save & Reload",
    "peers.privateOnlyLabel": "Private-only mode (use ONLY custom nodes above, disable public community relays)",
    "mesh.rdOk": "RustDesk ready",
    "mesh.rdOff": "RustDesk off",
    "mesh.sshOk": "SSH ready",
    "mesh.sshOff": "SSH off",
    "mesh.p2p": "P2P",
    "mesh.relay": "Relay",
    "mesh.sshKeyPrompt": "Includes initiator SSH public key",
    "mesh.sshKeyAllow": "Allow passwordless SSH login from this key",
    "assist.title": "Quick Assist",
    "assist.sub": "One-time tunnel, auto-cleaned on exit",
    "assist.endBtn": "End Session",
    "assist.helperTag": "Helper",
    "assist.targetTag": "Recipient",
    "assist.hostTitle": "Help Someone",
    "assist.hostDesc": "Generate a one-time assist code",
    "assist.hostBtn": "Generate Code",
    "assist.hosting": "Starting…",
    "assist.joinTitle": "Receive Help",
    "assist.joinDesc": "Paste the helper's assist code",
    "assist.joinPlaceholder": "Paste assist code…",
    "assist.joinBtn": "Accept Assist",
    "assist.joining": "Connecting…",
    "assist.optPort": "Local forward port",
    "assist.optTtl": "Auto-expire after",
    "assist.expiresIn": "Auto-closes in {m}m",
    "assist.readyHost": "Assist Tunnel Ready",
    "assist.peerJoined": "Peer Connected",
    "assist.peerWaiting": "Waiting for peer…",
    "assist.copyToken": "Copy Code",
    "assist.copyCmd": "Copy CLI Command",
    "assist.targetActive": "Receiving Assistance",
    "assist.targetActiveDesc": "Click End Session or quit anytime to disconnect and restore settings.",
    "assist.scriptsSummary": "No app on target? Copy one-click script",
    "doctor.title": "Diagnostics",
    "doctor.sub": "Read-only check for P2P, proxy, and hardware codecs",
    "doctor.runBtn": "Run Check",
    "doctor.running": "Checking…",
    "doctor.rerunBtn": "Re-run",
    "doctor.empty": "Click Run Check to inspect network and system health",
    "doctor.fixesTitle": "Suggested Fixes",
    "doctor.fixBtn": "Fix",
    "doctor.yamlSummary": "Proxy Bypass Rules (YAML)",
    "doctor.yamlHint": "Proxy config is never modified automatically; copy manually if needed",
    "doctor.pass": "Pass",
    "doctor.warn": "Warn",
    "doctor.fail": "Fail",
    "peers.title": "Relay Nodes",
    "peers.sub": "Auto-selected; manual action rarely needed",
    "peers.probeBtn": "Probe",
    "peers.applyBtn": "Apply Best",
    "peers.colNode": "Node",
    "peers.colStatus": "Status",
    "peers.colRtt": "Latency",
    "peers.colNote": "Detail",
    "peers.empty": "Click Probe to test public handshake nodes",
    "peers.alive": "Alive",
    "peers.dead": "Offline",
    "peers.best": "Selected Primary: ",
    "settings.title": "Settings",
    "settings.sub": "Language, startup, and updates",
    "settings.langTitle": "Language",
    "settings.langDesc": "Switch between Chinese and English",
    "settings.autostartTitle": "Launch at Login",
    "settings.autostartDesc": "Start TetherDesk automatically when you sign in",
    "settings.autoConnectTitle": "Auto-Connect on Launch",
    "settings.autoConnectDesc": "Connect to the selected saved network when TetherDesk opens; skipped if the mesh daemon is already running",
    "settings.bgServiceTitle": "Background mesh at boot (no login needed)",
    "settings.bgServiceDesc": "Registers the mesh as a system service: auto-connects to the network selected above before anyone logs in (UAC admin approval required)",
    "settings.bgServiceOn": "Background service running",
    "settings.bgServiceOff": "Not enabled",
    "settings.bgServiceEnabling": "Installing…",
    "toast.bgServiceOn": "Background mesh enabled",
    "toast.bgServiceOff": "Background mesh disabled",
    "settings.autoConnectEmpty": "No saved networks yet",
    "settings.autoUpdateTitle": "Auto-Check Updates",
    "settings.autoUpdateDesc": "Check GitHub Releases automatically on startup",
    "settings.versionTitle": "Version & Updates",
    "settings.updateIdle": "Check GitHub Releases for newer builds",
    "settings.checkBtn": "Check Updates",
    "settings.checking": "Checking…",
    "settings.updateNowBtn": "Update Now",
    "settings.updating": "Downloading…",
    "settings.latest": "Up to date (v{v})",
    "settings.foundUpdate": "v{latest} available (current v{cur})",
    "settings.releasesDesc": "Browse versions, changelogs, and installers",
    "settings.openReleasesBtn": "Open Releases ↗",
    "settings.themeTitle": "Gradient Theme",
    "settings.themeDesc": "macOS Liquid Glass & ambient backdrop mood",
    "theme.obsidianMist": "Obsidian Mist",
    "theme.auroraMidnight": "Aurora Midnight",
    "theme.titaniumDusk": "Titanium Dusk",
    "theme.deepSequoia": "Deep Sequoia",
    "mac.dockSub": "Apple Logo · 60fps",
    "mac.showcaseSub": "60fps RGB Timewarp · Liquid Glass",
    "mac.showcaseHint": "Click anywhere or press Esc to return",
    "linux.themeDesc": "Linux Liquid Glass & ambient backdrop mood",
    "linux.dockSub": "Tux · 60fps",
    "linux.showcaseSub": "60fps RGB Timewarp · Linux Liquid Glass",
    "toast.created": "Network created",
    "toast.joined": "Joined network",
    "toast.stopped": "Disconnected",
    "toast.assistStarted": "Assist code generated",
    "toast.assistJoined": "Connected to assist session",
    "toast.assistEnded": "Assist session ended cleanly",
    "toast.autostartOn": "Launch at login enabled",
    "toast.autostartOff": "Launch at login disabled",
    "toast.autoConnectOn": "Auto-connect on launch enabled",
    "toast.autoConnectOff": "Auto-connect on launch disabled",
    "toast.autoConnectNeedNet": "Create or save a network first",
    "toast.saved": "Settings saved",
    "toast.openingRd": "Opening RustDesk…",
    "toast.openingSsh": "Opening Terminal…",
  },
};

function detectBrowserLanguage() {
  const langs =
    Array.isArray(navigator.languages) && navigator.languages.length
      ? navigator.languages
      : [navigator.language || ""];
  const first = String(langs[0] || "").trim().toLowerCase();
  return first === "zh" || first.startsWith("zh-") || first.startsWith("zh_") ? "zh" : "en";
}

let currentLang = detectBrowserLanguage();
let currentTheme = "obsidian-mist";
let currentSettings = null;
let autoConnectSelection = "";
let latestOverview = null;
let latestUpdateInfo = null;
let currentInvite = { token: "", command: "", pin: null };

const MAC_THEMES = [
  {
    id: "obsidian-mist",
    i18nKey: "theme.obsidianMist",
    aura: "rgba(218, 224, 240, 0.18)",
    coreFillTop: "rgba(18, 20, 28, 0.22)",
    coreFillBottom: "rgba(6, 7, 11, 0.36)",
    rimRgb: "234, 238, 250",
    coreTint: "rgba(255, 255, 255, 0.96)",
    rgbWarm: "rgba(255, 142, 74, 0.30)",
    rgbCool: "rgba(110, 176, 255, 0.26)",
    ember: "rgba(255, 168, 86, 0.65)",
  },
  {
    id: "aurora-midnight",
    i18nKey: "theme.auroraMidnight",
    aura: "rgba(138, 168, 255, 0.26)",
    coreFillTop: "rgba(22, 30, 82, 0.22)",
    coreFillBottom: "rgba(9, 13, 38, 0.38)",
    rimRgb: "198, 218, 255",
    coreTint: "rgba(232, 242, 255, 0.98)",
    rgbWarm: "rgba(214, 126, 255, 0.34)",
    rgbCool: "rgba(74, 222, 255, 0.32)",
    ember: "rgba(214, 146, 255, 0.68)",
  },
  {
    id: "titanium-dusk",
    i18nKey: "theme.titaniumDusk",
    aura: "rgba(255, 198, 160, 0.22)",
    coreFillTop: "rgba(56, 38, 32, 0.22)",
    coreFillBottom: "rgba(19, 12, 11, 0.38)",
    rimRgb: "255, 228, 208",
    coreTint: "rgba(255, 246, 238, 0.98)",
    rgbWarm: "rgba(255, 142, 86, 0.36)",
    rgbCool: "rgba(226, 176, 248, 0.24)",
    ember: "rgba(255, 180, 108, 0.72)",
  },
  {
    id: "deep-sequoia",
    i18nKey: "theme.deepSequoia",
    aura: "rgba(98, 232, 218, 0.22)",
    coreFillTop: "rgba(16, 56, 62, 0.22)",
    coreFillBottom: "rgba(5, 20, 24, 0.38)",
    rimRgb: "190, 248, 240",
    coreTint: "rgba(234, 255, 250, 0.98)",
    rgbWarm: "rgba(255, 186, 112, 0.24)",
    rgbCool: "rgba(68, 242, 218, 0.36)",
    ember: "rgba(126, 248, 228, 0.66)",
  },
];

const LINUX_THEMES = [
  {
    id: "obsidian-mist",
    i18nKey: "theme.obsidianMist",
    aura: "rgba(216, 226, 246, 0.2)",
    coreFillTop: "rgba(18, 22, 32, 0.22)",
    coreFillBottom: "rgba(6, 8, 13, 0.36)",
    rimRgb: "234, 240, 252",
    coreTint: "rgba(255, 255, 255, 0.96)",
    rgbWarm: "rgba(255, 146, 78, 0.32)",
    rgbCool: "rgba(104, 182, 255, 0.28)",
    ember: "rgba(255, 172, 92, 0.68)",
  },
  {
    id: "aurora-midnight",
    i18nKey: "theme.auroraMidnight",
    aura: "rgba(148, 166, 255, 0.26)",
    coreFillTop: "rgba(26, 28, 84, 0.22)",
    coreFillBottom: "rgba(10, 12, 38, 0.38)",
    rimRgb: "204, 218, 255",
    coreTint: "rgba(236, 242, 255, 0.98)",
    rgbWarm: "rgba(222, 122, 255, 0.35)",
    rgbCool: "rgba(72, 226, 255, 0.33)",
    ember: "rgba(220, 146, 255, 0.7)",
  },
  {
    id: "titanium-dusk",
    i18nKey: "theme.titaniumDusk",
    aura: "rgba(255, 192, 152, 0.23)",
    coreFillTop: "rgba(58, 36, 30, 0.22)",
    coreFillBottom: "rgba(20, 12, 10, 0.38)",
    rimRgb: "255, 226, 204",
    coreTint: "rgba(255, 246, 238, 0.98)",
    rgbWarm: "rgba(255, 138, 78, 0.38)",
    rgbCool: "rgba(218, 174, 248, 0.25)",
    ember: "rgba(255, 178, 104, 0.74)",
  },
  {
    id: "deep-sequoia",
    i18nKey: "theme.deepSequoia",
    aura: "rgba(96, 236, 220, 0.23)",
    coreFillTop: "rgba(15, 56, 64, 0.22)",
    coreFillBottom: "rgba(5, 20, 24, 0.38)",
    rimRgb: "190, 248, 242",
    coreTint: "rgba(234, 255, 250, 0.98)",
    rgbWarm: "rgba(255, 184, 110, 0.25)",
    rgbCool: "rgba(66, 244, 220, 0.37)",
    ember: "rgba(124, 248, 230, 0.68)",
  },
];

function getMacThemeMeta(id) {
  return MAC_THEMES.find((x) => x.id === id) || MAC_THEMES[0];
}

function getLinuxThemeMeta(id) {
  return LINUX_THEMES.find((x) => x.id === id) || LINUX_THEMES[0];
}

function updateThemeLabels() {
  const meta = getMacThemeMeta(currentTheme);
  const label = t(meta.i18nKey);
  const dockTitle = document.getElementById("dock-theme-name");
  if (dockTitle) dockTitle.textContent = label;
  const showcaseLabel = document.getElementById("showcase-theme-label");
  if (showcaseLabel) showcaseLabel.textContent = label;
}

function applyMacTheme(themeId, persist = false) {
  const meta = getMacThemeMeta(themeId);
  currentTheme = meta.id;
  document.body.dataset.macTheme = currentTheme;
  try {
    localStorage.setItem("tetherdesk_mac_theme", currentTheme);
  } catch {
    // ignore storage errors
  }
  document.querySelectorAll("#settings-theme-picker .theme-chip").forEach((el) => {
    el.classList.toggle("active", el.dataset.theme === currentTheme);
  });
  document.querySelectorAll("#dock-swatches .dock-swatch").forEach((el) => {
    el.classList.toggle("active", el.dataset.theme === currentTheme);
  });
  updateThemeLabels();

  if (persist && invoke) {
    invoke("update_settings", {
      req: { language: null, auto_update: null, autostart: null, theme: currentTheme },
    })
      .then((updated) => {
        currentSettings = updated;
      })
      .catch(() => {});
  }
}

function t(key, vars = {}) {
  const dict = I18N[currentLang] || I18N.zh;
  let str = dict[key] || I18N.zh[key] || key;
  for (const [k, v] of Object.entries(vars)) {
    str = str.replace(`{${k}}`, String(v));
  }
  return str;
}

function applyI18n() {
  document.documentElement.lang = currentLang === "en" ? "en" : "zh-CN";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    el.placeholder = t(el.dataset.i18nPlaceholder);
  });
  document.querySelectorAll("#lang-segmented .seg-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lang === currentLang);
  });
  updateThemeLabels();
  if (latestOverview) renderOverview(latestOverview);
  if (latestUpdateInfo) renderUpdateInfo(latestUpdateInfo);
}

function showToast(msg, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.borderColor = isError ? "rgba(239,68,68,0.5)" : "rgba(255,255,255,0.18)";
  el.classList.remove("hidden");
  clearTimeout(showToast._timer);
  showToast._timer = setTimeout(() => el.classList.add("hidden"), 3400);
}

async function copyText(text, label) {
  try {
    await navigator.clipboard.writeText(text);
    showToast(label || t("common.copied"));
  } catch {
    showToast(t("common.copyFail"), true);
  }
}
window.copyText = copyText;

function escapeHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

// Sidebar navigation
document.querySelectorAll(".nav-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    btn.classList.add("active");
    document.getElementById(`view-${btn.dataset.view}`).classList.add("active");
    if (btn.dataset.view === "doctor") refreshKernelLogs();
  });
});

// ===== OVERVIEW & MESH =====
let overviewInFlight = false;

function setInnerHtmlIfChanged(el, html) {
  if (!el || el._lastHtml === html) return false;
  el._lastHtml = html;
  el.innerHTML = html;
  return true;
}

async function refreshOverview(syncSsh = false) {
  if (!invoke || overviewInFlight) return;
  overviewInFlight = true;
  try {
    const data = await invoke("get_overview", { syncSsh });
    latestOverview = data;
    renderOverview(data);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    overviewInFlight = false;
  }
}

function renderProfilesBar(profiles) {
  const bar = document.getElementById("profiles-bar");
  if (!bar) return;
  if (!profiles || profiles.length === 0) {
    bar.classList.add("hidden");
    return;
  }
  bar.classList.remove("hidden");
  const html =
    `<span class="muted small">${escapeHtml(t("mesh.profilesLabel"))}</span>` +
    profiles
      .map((p) => {
        const label = p.display_name ? `${p.display_name} (${p.network_name})` : p.network_name;
        const privTag = p.private_only ? " 🔒" : "";
        return `<span class="profile-pill ${p.is_active ? "active" : ""}" data-action="switch-profile" data-network="${escapeHtml(p.network_name)}">
          <span>${escapeHtml(label)}${privTag}</span>
          <button type="button" class="profile-del" title="Delete" data-action="delete-profile" data-network="${escapeHtml(p.network_name)}">×</button>
        </span>`;
      })
      .join("");
  setInnerHtmlIfChanged(bar, html);
}

// Keeps the "auto-connect on launch" settings dropdown in sync with saved
// networks coming from the overview payload (rebuilt only when they change).
function syncAutoConnectOptions(profiles) {
  const select = document.getElementById("auto-connect-network-select");
  if (!select) return;
  const list = profiles || [];
  const names = list.map((p) => p.network_name);
  const signature = `${currentLang}\n${names.join("\n")}`;
  if (select.dataset.sig === signature) return;
  select.dataset.sig = signature;
  const prev = autoConnectSelection || select.value;
  select.innerHTML = "";
  if (names.length === 0) {
    const opt = document.createElement("option");
    opt.value = "";
    opt.textContent = t("settings.autoConnectEmpty");
    select.appendChild(opt);
    select.disabled = true;
    return;
  }
  select.disabled = false;
  for (const p of list) {
    const opt = document.createElement("option");
    opt.value = p.network_name;
    opt.textContent = p.display_name ? `${p.display_name} (${p.network_name})` : p.network_name;
    select.appendChild(opt);
  }
  select.value = names.includes(prev) ? prev : names[0];
}

function renderTunnelsPanel(data, remotes) {
  const sel = document.getElementById("tunnel-device-select");
  const listEl = document.getElementById("tunnels-list");
  if (!sel || !listEl) return;

  const prevVal = sel.value;
  const selHtml =
    remotes.length === 0
      ? `<option value="">--</option>`
      : remotes
          .map(
            (d) =>
              `<option value="${escapeHtml(d.ipv4)}|${escapeHtml(d.hostname)}">${escapeHtml(d.hostname)} (${escapeHtml(d.ipv4)})</option>`
          )
          .join("");
  if (setInnerHtmlIfChanged(sel, selHtml) && prevVal && [...sel.options].some((o) => o.value === prevVal)) {
    sel.value = prevVal;
  }

  const fwds = data.custom_forwards || [];
  const listHtml =
    fwds.length === 0
      ? `<div class="muted small" style="padding: 6px 2px;">${escapeHtml(t("tunnels.empty"))}</div>`
      : fwds
          .map(
            (f) => `<div class="tunnel-row">
        <div>
          <span class="badge ${f.active ? "pass" : "warn"}">${escapeHtml(f.label)}</span>
          <span class="mono small" style="margin-left: 8px;">${escapeHtml(f.local_bind)} → ${escapeHtml(f.remote_host)}:${f.remote_port}</span>
        </div>
        <div class="actions">
          <button type="button" class="btn secondary small-btn" data-action="copy-text" data-text="${escapeHtml(f.local_bind)}">${t("common.copy")}</button>
          <button type="button" class="btn secondary small-btn" data-action="open-tunnel-web" data-port="${f.local_port}">${t("tunnels.openWeb")}</button>
          <button type="button" class="btn ghost small-btn" data-action="remove-tunnel" data-bind="${escapeHtml(f.local_bind)}" data-port="${f.local_port}">${t("tunnels.remove")}</button>
        </div>
      </div>`
          )
          .join("");
  setInnerHtmlIfChanged(listEl, listHtml);
}

const openPrefDrawers = new Set();

function renderOverview(data) {
  const running = Boolean(data.node && data.node.running);
  document.getElementById("mesh-status-dot").classList.toggle("online", running);
  document.getElementById("sidebar-status-text").textContent = running
    ? t("status.onlineN", { n: data.node.peer_count || 0 })
    : t("status.offline");

  renderProfilesBar(data.profiles || []);
  syncAutoConnectOptions(data.profiles || []);

  // Keep Private Peers editor synced when user isn't actively typing in it
  const customPeersEl = document.getElementById("custom-peers-input");
  const privToggle = document.getElementById("toggle-private-only");
  if (customPeersEl && document.activeElement !== customPeersEl) {
    customPeersEl.value = (data.custom_peers || []).join("\n");
  }
  if (privToggle && document.activeElement !== privToggle) {
    privToggle.checked = Boolean(data.private_only);
  }

  document.getElementById("mesh-onboarding").classList.toggle("hidden", running);
  document.getElementById("mesh-connected-area").classList.toggle("hidden", !running);
  document.getElementById("btn-invite-more").classList.toggle("hidden", !running);
  document.getElementById("btn-refresh-mesh").classList.toggle("hidden", !running);
  document.getElementById("btn-stop-mesh").classList.toggle("hidden", !running);

  if (running) {
    const modeTag = data.private_only ? "Private-Only" : data.node.no_tun ? "Zero-TUN" : "TUN";
    document.getElementById("connected-net-info").textContent =
      `${data.network_name || "-"} · ${data.hostname} · ${modeTag}`;

    const container = document.getElementById("devices-cards");
    const remotes = (data.devices || []).filter((d) => !d.is_local);
    const prefsMap = data.device_prefs || {};
    const ides = data.detected_ides || [
      { kind: "antigravity", name: "Antigravity", available: false },
      { kind: "cursor", name: "Cursor", available: false },
      { kind: "vscode", name: "VS Code", available: false },
    ];

    const editingPrefInput =
      document.activeElement &&
      container.contains(document.activeElement) &&
      document.activeElement.tagName === "INPUT";

    if (editingPrefInput) {
      // Avoid clobbering user input in the SSH/Note drawer during 5s polling
    } else if (remotes.length === 0) {
      setInnerHtmlIfChanged(
        container,
        `<div class="card empty" style="grid-column: 1 / -1;">${escapeHtml(t("mesh.waitingPeers"))}</div>`
      );
    } else {
      const devicesHtml = remotes
        .map((d) => {
          const prefKey = (d.hostname || "").toLowerCase();
          const pref = prefsMap[prefKey] || {};
          const linkBadge = d.is_p2p
            ? `<span class="badge pass">${t("mesh.p2p")} · ${escapeHtml(d.rtt_ms)} ms</span>`
            : `<span class="badge warn">${t("mesh.relay")} · ${escapeHtml(d.rtt_ms)} ms</span>`;
          const rdTarget = d.rustdesk_target || d.ipv4;
          const rdState = d.rustdesk_21118 ? t("mesh.rdOk") : t("mesh.rdOff");
          const sshState = d.ssh_22 ? t("mesh.sshOk") : t("mesh.sshOff");
          const natNote = d.nat_type && d.nat_type !== "-" ? ` · ${escapeHtml(d.nat_type)}` : "";
          const titleText = pref.display_label
            ? `${escapeHtml(pref.display_label)} <span class="muted small mono">(${escapeHtml(d.hostname)})</span>`
            : escapeHtml(d.hostname);
          const sshUserNote = pref.ssh_user ? ` · ${escapeHtml(pref.ssh_user)}@${escapeHtml(d.ssh_alias)}` : "";
          const drawerOpen = openPrefDrawers.has(prefKey);
          const safeId = prefKey.replace(/[^a-z0-9_-]/g, "_");
          const ideButtons = ides
            .map(
              (ide) =>
                `<button type="button" class="ide-btn ${ide.available ? "detected" : ""}" data-action="open-ide" data-ssh-alias="${escapeHtml(d.ssh_alias)}" data-hostname="${escapeHtml(d.hostname)}" data-ide-kind="${escapeHtml(ide.kind)}">${escapeHtml(ide.name)} ↗</button>`
            )
            .join("");

          return `
            <div class="device-card">
              <div class="device-top">
                <div>
                  <div class="device-name">${titleText}</div>
                  <div class="device-sublabel mono">${escapeHtml(d.ipv4)}${natNote}${sshUserNote}</div>
                </div>
                ${linkBadge}
              </div>
              <div class="device-meta">
                <span>${rdState}</span>
                <span>·</span>
                <span>${sshState}</span>
              </div>
              <div class="device-btns">
                <button type="button" class="btn primary" data-action="open-device" data-target="${escapeHtml(rdTarget)}" data-via-ssh="false">${t("mesh.openDesktop")}</button>
                <button type="button" class="btn secondary" data-action="open-device" data-target="${escapeHtml(d.ssh_alias)}" data-via-ssh="true">${t("mesh.openSsh")}</button>
                <button type="button" class="btn ghost small-btn" data-action="toggle-pref-drawer" data-pref-key="${escapeHtml(prefKey)}">⚙ ${t("mesh.devicePrefsBtn")}</button>
              </div>
              <div class="ide-row">${ideButtons}</div>
              <div class="device-pref-drawer ${drawerOpen ? "" : "hidden"}" id="pref-drawer-${safeId}">
                <div class="device-pref-grid">
                  <input id="pref-label-${safeId}" type="text" value="${escapeHtml(pref.display_label || "")}" placeholder="${escapeHtml(t("mesh.prefLabelPh"))}" />
                  <input id="pref-user-${safeId}" type="text" value="${escapeHtml(pref.ssh_user || "")}" placeholder="${escapeHtml(t("mesh.prefUserPh"))}" />
                </div>
                <input id="pref-dir-${safeId}" type="text" value="${escapeHtml(pref.remote_dir || "")}" placeholder="${escapeHtml(t("mesh.prefDirPh"))}" />
                <div class="actions">
                  <button type="button" class="btn primary small-btn" data-action="save-device-pref" data-hostname="${escapeHtml(d.hostname)}" data-safe-id="${escapeHtml(safeId)}">${t("mesh.prefSave")}</button>
                </div>
              </div>
            </div>`;
        })
        .join("");
      setInnerHtmlIfChanged(container, devicesHtml);
    }

    renderTunnelsPanel(data, remotes);
  }

  renderAssistPanel(data.assist);
}

function showInviteBanner(token, command, pin) {
  currentInvite = { token, command, pin };
  const banner = document.getElementById("invite-banner");
  const pinEl = document.getElementById("invite-pin-line");
  const qrWrap = document.getElementById("invite-qr-wrap");
  document.getElementById("invite-code-text").textContent = token;
  if (qrWrap) {
    qrWrap.classList.add("hidden");
    qrWrap.innerHTML = "";
  }
  if (pin) {
    pinEl.classList.remove("hidden");
    pinEl.innerHTML = `PIN: <strong>${escapeHtml(pin)}</strong>`;
  } else {
    pinEl.classList.add("hidden");
  }
  banner.classList.remove("hidden");
}

document.getElementById("btn-close-invite").onclick = () =>
  document.getElementById("invite-banner").classList.add("hidden");
document.getElementById("btn-copy-invite-token").onclick = () => copyText(currentInvite.token);
document.getElementById("btn-copy-invite-cmd").onclick = () => copyText(currentInvite.command);
document.getElementById("btn-toggle-invite-qr").onclick = async () => {
  const qrWrap = document.getElementById("invite-qr-wrap");
  if (!qrWrap || !currentInvite.token) return;
  if (!qrWrap.classList.contains("hidden")) {
    qrWrap.classList.add("hidden");
    return;
  }
  try {
    const svg = await invoke("render_qr_svg", { content: currentInvite.token });
    qrWrap.innerHTML = svg;
    qrWrap.classList.remove("hidden");
  } catch (err) {
    showToast(String(err), true);
  }
};

document.getElementById("btn-invite-more").onclick = async () => {
  try {
    const res = await invoke("export_pack", { usePin: false });
    const match = res.command.match(/'([^']+)'/);
    showInviteBanner(match ? match[1] : res.command, res.command, res.pin);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.openDevice = async (target, viaSsh) => {
  try {
    await invoke("open_device", { target, viaSsh });
    showToast(viaSsh ? t("toast.openingSsh") : t("toast.openingRd"));
  } catch (err) {
    showToast(String(err), true);
  }
};

window.openDeviceIde = async (sshAlias, hostname, ideKind) => {
  try {
    const msg = await invoke("open_device_ide", {
      sshAlias,
      hostname,
      ideKind,
      remoteDir: null,
    });
    showToast(msg);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.togglePrefDrawer = (prefKey) => {
  if (openPrefDrawers.has(prefKey)) {
    openPrefDrawers.delete(prefKey);
  } else {
    openPrefDrawers.add(prefKey);
  }
  if (latestOverview) renderOverview(latestOverview);
};

window.saveDevicePrefUi = async (hostname, safeId) => {
  try {
    const displayLabel = document.getElementById(`pref-label-${safeId}`)?.value?.trim() || null;
    const sshUser = document.getElementById(`pref-user-${safeId}`)?.value?.trim() || null;
    const remoteDir = document.getElementById(`pref-dir-${safeId}`)?.value?.trim() || null;
    await invoke("save_device_pref", {
      req: {
        hostname,
        display_label: displayLabel,
        ssh_user: sshUser,
        remote_dir: remoteDir,
      },
    });
    openPrefDrawers.delete(hostname.toLowerCase());
    showToast(t("toast.saved"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.switchProfile = async (networkName) => {
  try {
    const msg = await invoke("switch_profile", { networkName });
    showToast(msg);
    await refreshOverview(true);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.deleteProfile = async (networkName) => {
  try {
    await invoke("delete_profile", { networkName });
    showToast(t("toast.saved"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

window.openLocalTunnelWeb = async (port) => {
  try {
    await invoke("open_external_url", { url: `http://127.0.0.1:${port}` });
  } catch (err) {
    showToast(String(err), true);
  }
};

window.removeTunnel = async (bindAddr, localPort) => {
  try {
    await invoke("remove_custom_forward", { bindAddr, localPort });
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

// Centralized CSP-safe click delegation for all dynamically rendered controls
// (Tauri v2 injects script-src nonces/hashes which invalidate inline onclick="..." handlers).
document.addEventListener("click", (e) => {
  const el = e.target?.closest?.("[data-action]");
  if (!el) return;
  const action = el.dataset.action;
  switch (action) {
    case "open-device":
      if (el.dataset.target) {
        window.openDevice(el.dataset.target, el.dataset.viaSsh === "true");
      }
      break;
    case "open-ide":
      window.openDeviceIde(el.dataset.sshAlias, el.dataset.hostname, el.dataset.ideKind);
      break;
    case "toggle-pref-drawer":
      window.togglePrefDrawer(el.dataset.prefKey);
      break;
    case "save-device-pref":
      window.saveDevicePrefUi(el.dataset.hostname, el.dataset.safeId);
      break;
    case "switch-profile":
      window.switchProfile(el.dataset.network);
      break;
    case "delete-profile":
      e.stopPropagation();
      window.deleteProfile(el.dataset.network);
      break;
    case "copy-text":
      copyText(el.dataset.text || "");
      break;
    case "open-tunnel-web":
      window.openLocalTunnelWeb(Number(el.dataset.port));
      break;
    case "remove-tunnel":
      window.removeTunnel(el.dataset.bind, Number(el.dataset.port));
      break;
    case "apply-fix":
      window.applyFix(el.dataset.kind);
      break;
    default:
      break;
  }
});

document.querySelectorAll(".preset-chip").forEach((chip) => {
  chip.addEventListener("click", () => {
    const rp = document.getElementById("tunnel-remote-port");
    const lbl = document.getElementById("tunnel-label");
    if (rp) rp.value = chip.dataset.rport || "";
    if (lbl) lbl.value = chip.dataset.label || "";
  });
});

document.getElementById("btn-add-tunnel")?.addEventListener("click", async () => {
  const selVal = document.getElementById("tunnel-device-select")?.value || "";
  const [remoteIp, remoteHost] = selVal.split("|");
  const remotePort = parseInt(document.getElementById("tunnel-remote-port")?.value || "", 10);
  const localRaw = document.getElementById("tunnel-local-port")?.value?.trim();
  const localPort = localRaw ? parseInt(localRaw, 10) : null;
  const label = document.getElementById("tunnel-label")?.value?.trim() || "";
  if (!remoteIp || !remotePort || remotePort < 1 || remotePort > 65535) {
    showToast("Please select a device and enter a valid remote port (1-65535)", true);
    return;
  }
  try {
    const res = await invoke("add_custom_forward", {
      req: {
        label,
        remote_host: remoteHost || remoteIp,
        remote_ip: remoteIp,
        remote_port: remotePort,
        local_port: localPort,
      },
    });
    document.getElementById("tunnel-remote-port").value = "";
    document.getElementById("tunnel-local-port").value = "";
    document.getElementById("tunnel-label").value = "";
    showToast(`${res.label}: ${res.local_bind}`);
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
});

document.getElementById("btn-refresh-mesh").onclick = async () => {
  await refreshOverview(true);
};

document.getElementById("btn-stop-mesh").onclick = async () => {
  try {
    await invoke("stop_mesh");
    document.getElementById("invite-banner").classList.add("hidden");
    showToast(t("toast.stopped"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
};

document.getElementById("btn-init-mesh").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("mesh.creating");
  try {
    const customPeerRaw = document.getElementById("init-custom-peer")?.value?.trim() || "";
    const customPeers = customPeerRaw
      ? customPeerRaw
          .split(/[\s,]+/)
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    const res = await invoke("init_mesh", {
      req: {
        name: document.getElementById("init-name").value.trim() || null,
        subnet: null,
        fixed_ip: document.getElementById("init-ip").value.trim() || null,
        use_pin: document.getElementById("init-pin").checked,
        no_tun: document.getElementById("init-notun").checked,
        custom_peers: customPeers,
        private_only: Boolean(document.getElementById("init-private-only")?.checked),
      },
    });
    showInviteBanner(res.token, res.join_command, res.pin);
    showToast(t("toast.created"));
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("mesh.createBtn");
  }
};

async function checkJoinTokenInput() {
  const tokenStr = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  const pinWrap = document.getElementById("join-pin-wrap");
  const sshBox = document.getElementById("join-ssh-confirm");

  if (!tokenStr.startsWith("tether://")) {
    pinWrap.classList.add("hidden");
    sshBox.classList.add("hidden");
    return;
  }
  try {
    const p = await invoke("inspect_token", { tokenStr, pin });
    if (p.pin_required) {
      pinWrap.classList.remove("hidden");
      sshBox.classList.add("hidden");
    } else {
      if (!pin) pinWrap.classList.add("hidden");
      if (p.ssh_key_fingerprint) {
        sshBox.classList.remove("hidden");
        sshBox.innerHTML = `
          <div>${t("mesh.sshKeyPrompt")}</div>
          <div class="mono muted">${escapeHtml(p.ssh_key_fingerprint)}</div>
          <label class="checkbox">
            <input type="checkbox" id="accept-ssh-key-cb" />
            <span>${t("mesh.sshKeyAllow")}</span>
          </label>`;
      } else {
        sshBox.classList.add("hidden");
      }
    }
  } catch {
    // wait for complete input
  }
}

document.getElementById("join-token").addEventListener("input", checkJoinTokenInput);
document.getElementById("join-pin").addEventListener("input", checkJoinTokenInput);

document.getElementById("btn-join-mesh").onclick = async (e) => {
  const token = document.getElementById("join-token").value.trim();
  const pin = document.getElementById("join-pin").value.trim() || null;
  if (!token) return;

  const acceptCb = document.getElementById("accept-ssh-key-cb");
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("mesh.joining");
  try {
    await invoke("join_mesh", {
      req: {
        token,
        pin,
        fixed_ip: document.getElementById("join-ip").value.trim() || null,
        no_tun: document.getElementById("join-notun").checked,
        accept_ssh_key: Boolean(acceptCb && acceptCb.checked),
      },
    });
    document.getElementById("join-token").value = "";
    document.getElementById("join-pin").value = "";
    showToast(t("toast.joined"));
    await refreshOverview(true);
  } catch (err) {
    if (String(err).includes("PIN")) {
      document.getElementById("join-pin-wrap").classList.remove("hidden");
    }
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("mesh.joinBtn");
  }
};

// ===== ASSIST =====
let latestAssistSnap = null;

function renderAssistPanel(assist) {
  const panel = document.getElementById("assist-active-panel");
  const setupCards = document.getElementById("assist-setup-cards");
  const stopBtn = document.getElementById("btn-stop-assist");
  const badge = document.getElementById("assist-badge");

  latestAssistSnap = assist && assist.active ? assist : null;

  if (!latestAssistSnap) {
    panel.classList.add("hidden");
    setupCards.classList.remove("hidden");
    stopBtn.classList.add("hidden");
    badge.classList.add("hidden");
    return;
  }

  panel.classList.remove("hidden");
  setupCards.classList.add("hidden");
  stopBtn.classList.remove("hidden");
  badge.classList.remove("hidden");

  if (assist.role === "host") {
    const connBadge = assist.remote_connected
      ? `<span class="badge pass">${t("assist.peerJoined")}</span>`
      : `<span class="badge warn">${t("assist.peerWaiting")}</span>`;
    const ttlBadge = assist.expires_at
      ? `<span class="badge warn">${escapeHtml(
          t("assist.expiresIn", {
            m: Math.max(1, Math.ceil((assist.expires_at - Math.floor(Date.now() / 1000)) / 60)),
          })
        )}</span>`
      : "";
    const hostHtml = `
      <div class="card-header">
        <h3>${t("assist.readyHost")}</h3>
        <div class="actions">${ttlBadge}${connBadge}</div>
      </div>
      ${assist.pin ? `<div class="pin-banner">PIN: <strong>${escapeHtml(assist.pin)}</strong></div>` : ""}
      <div class="invite-body-split">
        <div style="flex: 1; min-width: 0;">
          <pre class="code-block">${escapeHtml(assist.token || "")}</pre>
          <div class="actions" style="margin-top: 10px;">
            <button type="button" class="btn primary" data-action="open-device" data-target="${escapeHtml(assist.local_forward || "")}" data-via-ssh="false">${t("mesh.openDesktop")}</button>
            <button class="btn secondary" id="btn-copy-assist-tok">${t("assist.copyToken")}</button>
            <button class="btn secondary" id="btn-copy-assist-cmd">${t("assist.copyCmd")}</button>
            <button class="btn secondary" id="btn-toggle-assist-qr">${t("common.qrCode")}</button>
          </div>
        </div>
        <div id="assist-qr-wrap" class="qr-box hidden"></div>
      </div>
      <details class="advanced">
        <summary>${t("assist.scriptsSummary")}</summary>
        <div class="actions" style="margin-top: 10px;">
          <button class="btn secondary small-btn" id="btn-copy-assist-mac">macOS (.command)</button>
          <button class="btn secondary small-btn" id="btn-copy-assist-linux">Linux (.sh)</button>
          <button class="btn secondary small-btn" id="btn-copy-assist-win">Windows (.ps1)</button>
        </div>
      </details>
    `;
    if (setInnerHtmlIfChanged(panel, hostHtml)) {
      document.getElementById("btn-copy-assist-tok").onclick = () => copyText(latestAssistSnap?.token || "");
      document.getElementById("btn-copy-assist-cmd").onclick = () => copyText(latestAssistSnap?.join_command || "");
      document.getElementById("btn-toggle-assist-qr").onclick = async () => {
        const box = document.getElementById("assist-qr-wrap");
        const tok = latestAssistSnap?.token;
        if (!box || !tok) return;
        if (!box.classList.contains("hidden")) {
          box.classList.add("hidden");
          return;
        }
        try {
          box.innerHTML = await invoke("render_qr_svg", { content: tok });
          box.classList.remove("hidden");
        } catch (err) {
          showToast(String(err), true);
        }
      };
      document.getElementById("btn-copy-assist-mac").onclick = () => copyText(latestAssistSnap?.macos_script || "");
      document.getElementById("btn-copy-assist-linux").onclick = () => copyText(latestAssistSnap?.linux_script || "");
      document.getElementById("btn-copy-assist-win").onclick = () => copyText(latestAssistSnap?.windows_script || "");
    }
  } else {
    const targetHtml = `
      <div class="card-header">
        <h3>${t("assist.targetActive")}</h3>
        <span class="badge pass">${t("status.connected")}</span>
      </div>
      <p class="muted">${t("assist.targetActiveDesc")}</p>
    `;
    setInnerHtmlIfChanged(panel, targetHtml);
  }
}

document.getElementById("assist-join-token").addEventListener("input", async () => {
  const tokenStr = document.getElementById("assist-join-token").value.trim();
  const wrap = document.getElementById("assist-pin-wrap");
  if (!tokenStr.startsWith("tether://")) {
    wrap.classList.add("hidden");
    return;
  }
  try {
    const p = await invoke("inspect_token", { tokenStr, pin: null });
    wrap.classList.toggle("hidden", !p.pin_required);
  } catch {
    wrap.classList.add("hidden");
  }
});

document.getElementById("btn-assist-host").onclick = async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("assist.hosting");
  try {
    const port = parseInt(document.getElementById("assist-port").value, 10) || 21128;
    const usePin = document.getElementById("assist-pin").checked;
    const ttlMinutes = parseInt(document.getElementById("assist-ttl")?.value || "120", 10) || 120;
    const snap = await invoke("start_assist_host", { port, usePin, ttlMinutes });
    renderAssistPanel(snap);
    showToast(t("toast.assistStarted"));
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("assist.hostBtn");
  }
};

document.getElementById("btn-assist-join").onclick = async (e) => {
  const tokenStr = document.getElementById("assist-join-token").value.trim();
  const pin = document.getElementById("assist-join-pin").value.trim() || null;
  if (!tokenStr) return;

  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("assist.joining");
  try {
    const snap = await invoke("start_assist_join", { tokenStr, pin });
    renderAssistPanel(snap);
    showToast(t("toast.assistJoined"));
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("assist.joinBtn");
  }
};

document.getElementById("btn-stop-assist").onclick = async () => {
  await invoke("stop_assist");
  renderAssistPanel(null);
  showToast(t("toast.assistEnded"));
};

// ===== DOCTOR =====
async function runDoctorUi() {
  const btn = document.getElementById("btn-run-doctor");
  btn.disabled = true;
  btn.textContent = t("doctor.running");
  try {
    const rep = await invoke("run_doctor");
    const list = document.getElementById("doctor-checks");
    list.innerHTML = rep.checks
      .map((c) => {
        const cls = c.severity === "pass" ? "pass" : c.severity === "warn" ? "warn" : "fail";
        const label =
          c.severity === "pass" ? t("doctor.pass") : c.severity === "warn" ? t("doctor.warn") : t("doctor.fail");
        return `<div class="check-item">
          <div class="check-top">
            <span class="badge ${cls}">${label}</span>
            <strong>${escapeHtml(c.title)}</strong>
          </div>
          <div>${escapeHtml(c.summary)}</div>
          ${c.detail ? `<div class="muted small" style="margin-top:4px">${escapeHtml(c.detail)}</div>` : ""}
        </div>`;
      })
      .join("");

    const fixCard = document.getElementById("doctor-fixes-card");
    const fixList = document.getElementById("doctor-fixes-list");
    if (rep.fix_actions && rep.fix_actions.length > 0) {
      fixCard.classList.remove("hidden");
      fixList.innerHTML = rep.fix_actions
        .map(
          (f) => `<div class="fix-row">
            <span>${escapeHtml(f.description)}</span>
            <button type="button" class="btn primary small-btn" data-action="apply-fix" data-kind="${escapeHtml(f.kind)}">${t("doctor.fixBtn")}</button>
          </div>`
        )
        .join("");
    } else {
      fixCard.classList.add("hidden");
    }

    const yamlCard = document.getElementById("doctor-yaml-card");
    if (rep.proxy_yaml_snippet) {
      yamlCard.classList.remove("hidden");
      document.getElementById("doctor-yaml").textContent = rep.proxy_yaml_snippet;
      document.getElementById("btn-copy-yaml").onclick = () => copyText(rep.proxy_yaml_snippet);
    } else {
      yamlCard.classList.add("hidden");
    }
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("doctor.rerunBtn");
  }
}

window.applyFix = async (kind) => {
  try {
    const msg = await invoke("apply_doctor_fix", { kind });
    showToast(msg);
    await runDoctorUi();
  } catch (err) {
    showToast(String(err), true);
  }
};
document.getElementById("btn-run-doctor").onclick = runDoctorUi;

// ===== PEERS =====
async function probePeersUi(apply) {
  const btn = apply
    ? document.getElementById("btn-apply-peers")
    : document.getElementById("btn-probe-peers");
  btn.disabled = true;
  try {
    const sel = await invoke("refresh_peers", { apply });
    const sum = document.getElementById("peers-summary");
    sum.classList.remove("hidden");
    sum.innerHTML = `<div><strong>${t("peers.best")}</strong><span class="mono">${escapeHtml(sel.primary.join(", "))}</span></div>`;

    const tbody = document.getElementById("peers-tbody");
    tbody.innerHTML = sel.probed
      .map((p) => {
        const badge = p.reachable
          ? `<span class="badge pass">${t("peers.alive")}</span>`
          : `<span class="badge fail">${t("peers.dead")}</span>`;
        return `<tr>
          <td class="mono">${escapeHtml(p.uri)}</td>
          <td>${badge}</td>
          <td class="mono">${p.rtt_ms != null ? `${p.rtt_ms.toFixed(0)} ms` : "-"}</td>
          <td class="muted small">${escapeHtml(p.reason)}</td>
        </tr>`;
      })
      .join("");
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
  }
}
document.getElementById("btn-probe-peers").onclick = () => probePeersUi(false);
document.getElementById("btn-apply-peers").onclick = () => probePeersUi(true);

// ===== PRIVATE PEERS, KERNEL LOGS & DEEP LINKS =====
document.getElementById("btn-save-private-peers")?.addEventListener("click", async () => {
  const raw = document.getElementById("custom-peers-input")?.value || "";
  const customPeers = raw
    .split(/[\r\n,]+/)
    .map((s) => s.trim())
    .filter(Boolean);
  const privateOnly = Boolean(document.getElementById("toggle-private-only")?.checked);
  try {
    const msg = await invoke("update_private_peers", {
      req: { custom_peers: customPeers, private_only: privateOnly },
    });
    showToast(msg);
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  }
});

async function refreshKernelLogs() {
  if (!invoke) return;
  try {
    const info = await invoke("get_kernel_info", { lines: 120 });
    const metaEl = document.getElementById("kernel-meta-line");
    if (metaEl) {
      metaEl.textContent = `EasyTier ${info.version || "(not installed)"} · ${info.log_path}`;
    }
    const flagsEl = document.getElementById("kernel-flags-row");
    if (flagsEl) {
      flagsEl.innerHTML = [
        `<span class="badge ${info.latency_first ? "pass" : "warn"}">latency_first=${info.latency_first}</span>`,
        `<span class="badge ${info.enable_kcp_proxy ? "pass" : "warn"}">kcp_proxy=${info.enable_kcp_proxy}</span>`,
        `<span class="badge ${info.no_tun ? "pass" : "warn"}">no_tun=${info.no_tun}</span>`,
      ].join("");
    }
    const logEl = document.getElementById("kernel-log-pre");
    if (logEl) {
      logEl.textContent = info.logs || "(No EasyTier log output yet)";
      logEl.scrollTop = logEl.scrollHeight;
    }
  } catch (err) {
    showToast(String(err), true);
  }
}

document.getElementById("btn-refresh-logs")?.addEventListener("click", refreshKernelLogs);
document.getElementById("btn-upgrade-kernel")?.addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("kernel.upgrading");
  try {
    const msg = await invoke("upgrade_easytier_core");
    showToast(msg);
    await refreshKernelLogs();
    await refreshOverview(false);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("kernel.upgradeBtn");
  }
});

async function handlePendingDeeplink() {
  if (!invoke) return;
  try {
    const link = await invoke("get_pending_deeplink");
    if (!link || !link.startsWith("tether://")) return;
    let isAssist = false;
    try {
      const preview = await invoke("inspect_token", { tokenStr: link, pin: null });
      isAssist = preview.mode === "assist";
    } catch {
      // PIN-protected or unknown mode -> default to Mesh Join view
    }
    const viewName = isAssist ? "assist" : "mesh";
    document.querySelectorAll(".nav-btn").forEach((b) => {
      b.classList.toggle("active", b.dataset.view === viewName);
    });
    document.querySelectorAll(".view").forEach((v) => {
      v.classList.toggle("active", v.id === `view-${viewName}`);
    });
    if (isAssist) {
      const input = document.getElementById("assist-join-token");
      if (input) {
        input.value = link;
        input.dispatchEvent(new Event("input"));
      }
    } else {
      const input = document.getElementById("join-token");
      if (input) {
        input.value = link;
        input.dispatchEvent(new Event("input"));
      }
    }
  } catch {
    // ignore
  }
}

handlePendingDeeplink();

// ===== SETTINGS, LANGUAGE, AUTOSTART & GITHUB RELEASES UPDATER =====
async function loadSettings() {
  if (!invoke) {
    applyI18n();
    return;
  }
  try {
    const s = await invoke("get_settings");
    currentSettings = s;
    currentLang =
      s.language === "en" || s.language === "zh" ? s.language : detectBrowserLanguage();
    if (s.theme) {
      applyMacTheme(s.theme, false);
    }
    document.getElementById("toggle-autostart").checked = Boolean(s.autostart);
    document.getElementById("toggle-autoupdate").checked = Boolean(s.auto_update);
    const autoConnectToggle = document.getElementById("toggle-auto-connect");
    if (autoConnectToggle) {
      autoConnectToggle.checked = Boolean(s.auto_connect_profile);
    }
    autoConnectSelection = s.auto_connect_profile || "";
    const autoConnectSelect = document.getElementById("auto-connect-network-select");
    if (autoConnectSelect && autoConnectSelection && autoConnectSelect.options.length > 0) {
      autoConnectSelect.value = autoConnectSelection;
    }
    const bgToggle = document.getElementById("toggle-bg-service");
    if (bgToggle) {
      bgToggle.checked = Boolean(s.background_service_enabled);
    }
    refreshBackgroundServiceStatus();
    document.getElementById("sidebar-version").textContent = `v${s.version}`;
    document.getElementById("settings-version-chip").textContent = `v${s.version}`;
    applyI18n();

    if (s.auto_update) {
      checkUpdates(true);
    }
  } catch {
    applyI18n();
  }
}

document.querySelectorAll("#lang-segmented .seg-btn").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const lang = btn.dataset.lang;
    currentLang = lang;
    applyI18n();
    try {
      currentSettings = await invoke("update_settings", {
        req: { language: lang, auto_update: null, autostart: null, theme: null },
      });
      showToast(t("toast.saved"));
    } catch (err) {
      showToast(String(err), true);
    }
  });
});

document.getElementById("toggle-autostart").addEventListener("change", async (e) => {
  const checked = e.target.checked;
  try {
    currentSettings = await invoke("update_settings", {
      req: { language: null, auto_update: null, autostart: checked, theme: null },
    });
    e.target.checked = Boolean(currentSettings.autostart);
    showToast(checked ? t("toast.autostartOn") : t("toast.autostartOff"));
  } catch (err) {
    e.target.checked = !checked;
    showToast(String(err), true);
  }
});

document.getElementById("toggle-autoupdate").addEventListener("change", async (e) => {
  const checked = e.target.checked;
  try {
    currentSettings = await invoke("update_settings", {
      req: { language: null, auto_update: checked, autostart: null, theme: null },
    });
    showToast(t("toast.saved"));
  } catch (err) {
    e.target.checked = !checked;
    showToast(String(err), true);
  }
});

document.getElementById("toggle-auto-connect").addEventListener("change", async (e) => {
  const checked = e.target.checked;
  const select = document.getElementById("auto-connect-network-select");
  const name = select ? select.value : "";
  if (checked && !name) {
    e.target.checked = false;
    showToast(t("toast.autoConnectNeedNet"), true);
    return;
  }
  try {
    currentSettings = await invoke("set_auto_connect", {
      networkName: checked ? name : null,
    });
    autoConnectSelection = (currentSettings && currentSettings.auto_connect_profile) || "";
    showToast(checked ? t("toast.autoConnectOn") : t("toast.autoConnectOff"));
  } catch (err) {
    e.target.checked = !checked;
    showToast(String(err), true);
  }
});

document.getElementById("auto-connect-network-select").addEventListener("change", async (e) => {
  const toggle = document.getElementById("toggle-auto-connect");
  // Only persist the target while the feature is enabled.
  if (!toggle || !toggle.checked) return;
  const name = e.target.value;
  try {
    currentSettings = await invoke("set_auto_connect", {
      networkName: name || null,
    });
    autoConnectSelection = (currentSettings && currentSettings.auto_connect_profile) || "";
    showToast(t("toast.saved"));
  } catch (err) {
    showToast(String(err), true);
  }
});

async function refreshBackgroundServiceStatus() {
  const label = document.getElementById("bg-service-status");
  if (!label || !invoke) return;
  try {
    const st = await invoke("get_background_service_status");
    label.textContent = st.running
      ? t("settings.bgServiceOn")
      : st.installed
        ? t("settings.bgServiceOff")
        : t("settings.bgServiceOff");
  } catch {
    label.textContent = t("settings.bgServiceOff");
  }
}

document.getElementById("toggle-bg-service").addEventListener("change", async (e) => {
  const checked = e.target.checked;
  const label = document.getElementById("bg-service-status");
  if (checked) label.textContent = t("settings.bgServiceEnabling");
  e.target.disabled = true;
  try {
    currentSettings = checked
      ? await invoke("enable_background_service")
      : await invoke("disable_background_service");
    e.target.checked = Boolean(currentSettings.background_service_enabled);
    await refreshBackgroundServiceStatus();
    showToast(checked ? t("toast.bgServiceOn") : t("toast.bgServiceOff"));
  } catch (err) {
    e.target.checked = !checked;
    await refreshBackgroundServiceStatus();
    showToast(String(err), true);
  } finally {
    e.target.disabled = false;
  }
});

function renderUpdateInfo(info) {
  const txt = document.getElementById("update-status-text");
  const updateBtn = document.getElementById("btn-do-update");
  const dot = document.getElementById("update-dot");

  if (info.has_update) {
    txt.textContent = t("settings.foundUpdate", {
      latest: info.latest_version,
      cur: info.current_version,
    });
    updateBtn.classList.remove("hidden");
    dot.classList.remove("hidden");
  } else {
    txt.textContent = t("settings.latest", { v: info.current_version });
    updateBtn.classList.add("hidden");
    dot.classList.add("hidden");
  }
}

async function checkUpdates(silent = false) {
  const btn = document.getElementById("btn-check-update");
  if (!silent) {
    btn.disabled = true;
    btn.textContent = t("settings.checking");
  }
  try {
    const info = await invoke("check_for_updates");
    latestUpdateInfo = info;
    renderUpdateInfo(info);
    if (!silent) {
      showToast(
        info.has_update
          ? t("settings.foundUpdate", { latest: info.latest_version, cur: info.current_version })
          : t("settings.latest", { v: info.current_version })
      );
    }
  } catch (err) {
    if (!silent) showToast(String(err), true);
  } finally {
    if (!silent) {
      btn.disabled = false;
      btn.textContent = t("settings.checkBtn");
    }
  }
}

document.getElementById("btn-check-update").onclick = () => checkUpdates(false);

document.getElementById("btn-do-update").onclick = async (e) => {
  if (!latestUpdateInfo) return;
  const btn = e.currentTarget;
  btn.disabled = true;
  btn.textContent = t("settings.updating");
  try {
    const msg = await invoke("perform_update", {
      downloadUrl: latestUpdateInfo.download_url,
      releaseUrl: latestUpdateInfo.release_url,
      expectedSha256: latestUpdateInfo.asset_sha256 || null,
    });
    showToast(msg);
  } catch (err) {
    showToast(String(err), true);
  } finally {
    btn.disabled = false;
    btn.textContent = t("settings.updateNowBtn");
  }
};

async function openExternal(url) {
  try {
    await invoke("open_external_url", { url });
  } catch (err) {
    showToast(String(err), true);
  }
}

document.getElementById("btn-open-releases").onclick = () => openExternal(RELEASES_URL);
document.getElementById("btn-sidebar-releases").onclick = () => openExternal(RELEASES_URL);
document.getElementById("btn-open-repo").onclick = () => openExternal(REPO_URL);

// ===== PLATFORM CHROME (macOS LIQUID GLASS & LINUX FRAMELESS) =====
function updateMaximizeIcon(isMaximized) {
  document.body.classList.toggle("window-maximized", Boolean(isMaximized));
  document.getElementById("icon-win-max")?.classList.toggle("hidden", Boolean(isMaximized));
  document.getElementById("icon-win-restore")?.classList.toggle("hidden", !isMaximized);
}

let macExperienceInitialized = false;

function initMacExperience() {
  if (macExperienceInitialized) return;
  macExperienceInitialized = true;

  document.body.classList.add("platform-macos");

  // Restore saved gradient theme immediately (before async settings resolve)
  let initialTheme = currentTheme;
  try {
    const saved = localStorage.getItem("tetherdesk_mac_theme");
    if (saved) initialTheme = saved;
  } catch {
    // ignore
  }
  applyMacTheme(initialTheme, false);

  // Settings theme picker & floating dock theme swatches
  const bindThemeButtons = (selector) => {
    document.querySelectorAll(selector).forEach((btn) => {
      btn.addEventListener("click", () => {
        applyMacTheme(btn.dataset.theme, true);
      });
    });
  };
  bindThemeButtons("#settings-theme-picker .theme-chip");
  bindThemeButtons("#dock-swatches .dock-swatch");

  const cycleTheme = (delta) => {
    const idx = MAC_THEMES.findIndex((x) => x.id === currentTheme);
    const next = MAC_THEMES[(idx + delta + MAC_THEMES.length) % MAC_THEMES.length];
    applyMacTheme(next.id, true);
  };
  document.getElementById("btn-theme-prev")?.addEventListener("click", () => cycleTheme(-1));
  document.getElementById("btn-theme-next")?.addEventListener("click", () => cycleTheme(1));

  // Cursor-tracking Apple Liquid Glass glare on glass cards
  document.addEventListener(
    "pointermove",
    (e) => {
      const card = e.target?.closest?.(".card, .device-card");
      if (!card) return;
      const rect = card.getBoundingClientRect();
      card.style.setProperty("--mx", `${e.clientX - rect.left}px`);
      card.style.setProperty("--my", `${e.clientY - rect.top}px`);
    },
    { passive: true }
  );

  // Showcase mode toggle (fades cards so the 60fps glowing Apple ↔ Finder logo takes center stage)
  let showcaseActive = false;
  const setShowcase = (active) => {
    showcaseActive = Boolean(active);
    document.body.classList.toggle("mac-showcase", showcaseActive);
  };
  document.getElementById("btn-sidebar-logo")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("btn-showcase-toggle")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("btn-showcase-expand")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("mac-showcase-overlay")?.addEventListener("click", () => {
    setShowcase(false);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && showcaseActive) {
      setShowcase(false);
    }
  });

  // Pause / play motion control
  let motionPaused = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches || false;
  const syncMotionIcons = () => {
    document.getElementById("icon-motion-pause")?.classList.toggle("hidden", motionPaused);
    document.getElementById("icon-motion-play")?.classList.toggle("hidden", !motionPaused);
  };
  syncMotionIcons();
  document.getElementById("btn-logo-motion")?.addEventListener("click", () => {
    motionPaused = !motionPaused;
    syncMotionIcons();
  });

  // ===== 60fps BACKDROP-STYLE TRIM-PATH LIGHT-DRAW + TEMPORAL RGB TIMEWARP ENGINE =====
  // Mirrors Backdrop's exact 13.2s seamless loop observed frame-by-frame:
  //   - Progressive trim-path drawing & retraction along the Apple Logo & Finder contours
  //   - True temporal RGB Timewarp (Warm channel leads by +dt, Cool channel lags by -dt)
  //     -> warm amber-orange leading tips on draw-in, electric blue-violet trailing sparks on retract-out
  //   - Zero dead blank pause: smooth overlapping handoff between Apple Logo ↔ Finder Face
  const showcaseCanvas = document.getElementById("mac-logo-canvas");
  const sidebarCanvas = document.getElementById("mac-sidebar-logo-canvas");
  const miniCanvas = document.getElementById("mac-mini-logo-canvas");
  if (!sidebarCanvas && !showcaseCanvas) return;

  const showcaseCtx = showcaseCanvas ? showcaseCanvas.getContext("2d") : null;
  const sidebarCtx = sidebarCanvas ? sidebarCanvas.getContext("2d") : null;
  const miniCtx = miniCanvas ? miniCanvas.getContext("2d") : null;

  // Canonical Apple logo SVG geometry (viewBox 0 0 814 1000, centered at 407, 515)
  const APPLE_BODY_PATH = new Path2D(
    "M 788.1 340.9 c -5.8 4.5 -108.2 62.2 -108.2 190.5 c 0 148.4 130.3 200.9 134.2 202.2 c -0.6 3.2 -20.7 71.9 -68.7 141.9 c -42.8 61.6 -87.5 123.1 -155.5 123.1 s -85.5 -39.5 -164 -39.5 c -76.5 0 -103.7 40.8 -165.9 40.8 s -105.6 -57.1 -155.5 -127.4 C 46.7 790.7 0 663 0 541.8 c 0 -194.4 126.4 -297.5 250.8 -297.5 c 66.1 0 121.2 43.4 162.7 43.4 c 39.5 0 101.1 -46 176.3 -46 c 28.5 0 130.9 2.6 198.3 99.2 z"
  );
  const APPLE_LEAF_PATH = new Path2D(
    "M 554.1 159.4 c 31.1 -36.9 53.1 -88.1 53.1 -139.3 c 0 -7.1 -0.6 -14.3 -1.9 -20.1 c -50.6 1.9 -110.8 33.7 -147.1 75.8 c -28.5 32.4 -55.1 83.6 -55.1 135.5 c 0 7.8 1.3 15.6 1.9 18.1 c 3.2 0.6 8.4 1.3 13.6 1.3 c 45.4 0 102.5 -30.4 135.5 -71.3 z"
  );

  // Precompute arc-length-parameterized polylines for silky 60fps trim-path drawing & retraction
  function buildPolylineFromCubics(cubics, stepsPerSeg = 22) {
    const pts = [];
    let totalLen = 0;
    for (let s = 0; s < cubics.length; s++) {
      const [x0, y0, x1, y1, x2, y2, x3, y3] = cubics[s];
      const startStep = s === 0 ? 0 : 1;
      for (let i = startStep; i <= stepsPerSeg; i++) {
        const t = i / stepsPerSeg;
        const mt = 1 - t;
        const x =
          mt * mt * mt * x0 +
          3 * mt * mt * t * x1 +
          3 * mt * t * t * x2 +
          t * t * t * x3;
        const y =
          mt * mt * mt * y0 +
          3 * mt * mt * t * y1 +
          3 * mt * t * t * y2 +
          t * t * t * y3;
        if (pts.length > 0) {
          const prev = pts[pts.length - 1];
          totalLen += Math.hypot(x - prev.x, y - prev.y);
        }
        pts.push({ x, y, len: totalLen });
      }
    }
    const inv = totalLen > 0 ? 1 / totalLen : 1;
    for (let i = 0; i < pts.length; i++) pts[i].u = pts[i].len * inv;
    return pts;
  }

  // Exact absolute cubic Beziers for canonical Apple body & leaf
  const APPLE_BODY_POLY = buildPolylineFromCubics([
    [788.1, 340.9, 782.3, 345.4, 679.9, 403.1, 679.9, 531.4],
    [679.9, 531.4, 679.9, 679.8, 810.2, 732.3, 814.1, 733.6],
    [814.1, 733.6, 813.5, 736.8, 793.4, 805.5, 745.4, 875.5],
    [745.4, 875.5, 702.6, 937.1, 657.9, 998.6, 589.9, 998.6],
    [589.9, 998.6, 521.9, 998.6, 504.4, 959.1, 425.9, 959.1],
    [425.9, 959.1, 349.4, 959.1, 322.2, 999.9, 260.0, 999.9],
    [260.0, 999.9, 197.8, 999.9, 154.4, 942.8, 104.5, 872.5],
    [104.5, 872.5, 46.7, 790.7, 0.0, 663.0, 0.0, 541.8],
    [0.0, 541.8, 0.0, 347.4, 126.4, 244.3, 250.8, 244.3],
    [250.8, 244.3, 316.9, 244.3, 372.0, 287.7, 413.5, 287.7],
    [413.5, 287.7, 453.0, 287.7, 514.6, 241.7, 589.8, 241.7],
    [589.8, 241.7, 618.3, 241.7, 720.7, 244.3, 788.1, 340.9],
  ], 24);

  const APPLE_LEAF_POLY = buildPolylineFromCubics([
    [554.1, 159.4, 585.2, 122.5, 607.2, 71.3, 607.2, 20.1],
    [607.2, 20.1, 607.2, 13.0, 606.6, 5.8, 605.3, 0.0],
    [605.3, 0.0, 554.7, 1.9, 494.5, 33.7, 458.2, 75.8],
    [458.2, 75.8, 429.7, 108.2, 403.1, 159.4, 403.1, 211.3],
    [403.1, 211.3, 403.1, 219.1, 404.4, 226.9, 405.0, 229.4],
    [405.0, 229.4, 408.2, 230.0, 413.4, 230.7, 418.6, 230.7],
    [418.6, 230.7, 464.0, 230.7, 521.1, 200.3, 554.1, 159.4],
  ], 18);

  // Continuous Finder S-nose + step + vertical drop + lower chin continuation
  const FINDER_NOSE_FULL_POLY = buildPolylineFromCubics([
    [0.125, -0.62, -0.025, -0.35, -0.105, -0.09, -0.08, 0.1],
    [-0.08, 0.1, -0.075, 0.155, -0.035, 0.165, 0.01, 0.165],
    [0.01, 0.165, 0.06, 0.165, 0.11, 0.165, 0.142, 0.165],
    [0.142, 0.165, 0.165, 0.165, 0.165, 0.18, 0.165, 0.205],
    [0.165, 0.205, 0.165, 0.28, 0.165, 0.35, 0.165, 0.415],
    [0.165, 0.415, 0.172, 0.56, 0.186, 0.7, 0.215, 0.84],
  ], 22);

  const FINDER_SMILE_POLY = buildPolylineFromCubics([
    [-0.43, 0.285, -0.22, 0.61, 0.22, 0.61, 0.43, 0.285],
  ], 48);

  function samplePolyPoint(poly, u) {
    const uc = u <= 0 ? 0 : u >= 1 ? 1 : u;
    let lo = 0;
    let hi = poly.length - 1;
    while (lo + 1 < hi) {
      const mid = (lo + hi) >> 1;
      if (poly[mid].u <= uc) lo = mid;
      else hi = mid;
    }
    const a = poly[lo];
    const b = poly[hi];
    const span = b.u - a.u;
    const f = span > 1e-6 ? (uc - a.u) / span : 0;
    return { x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f };
  }

  function traceTrimmedPoly(c, poly, u0, u1, scale = 1) {
    if (u1 - u0 <= 0.001) return false;
    const drawSpan = (a, b) => {
      const s = Math.max(0, Math.min(1, a));
      const e = Math.max(0, Math.min(1, b));
      if (e - s <= 0.001) return;
      const pStart = samplePolyPoint(poly, s);
      c.moveTo(pStart.x * scale, pStart.y * scale);
      for (let i = 0; i < poly.length; i++) {
        const pt = poly[i];
        if (pt.u > s && pt.u < e) {
          c.lineTo(pt.x * scale, pt.y * scale);
        }
      }
      const pEnd = samplePolyPoint(poly, e);
      c.lineTo(pEnd.x * scale, pEnd.y * scale);
    };
    c.beginPath();
    if (u1 <= 1 && u0 >= 0) {
      drawSpan(u0, u1);
    } else if (u0 < 0) {
      drawSpan(u0 + 1, 1);
      drawSpan(0, Math.min(1, u1));
    } else {
      drawSpan(u0, 1);
      drawSpan(0, Math.min(1, u1 - 1));
    }
    return true;
  }

  let width = 1060;
  let height = 700;
  let sbW = 202;
  let sbH = 152;
  let dpr = Math.min(window.devicePixelRatio || 1, 2);

  const resize = () => {
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    width = window.innerWidth;
    height = window.innerHeight;
    if (showcaseCanvas) {
      showcaseCanvas.width = Math.max(1, Math.round(width * dpr));
      showcaseCanvas.height = Math.max(1, Math.round(height * dpr));
    }
    if (sidebarCanvas) {
      const rect = sidebarCanvas.getBoundingClientRect();
      sbW = Math.max(140, Math.round(rect.width || 202));
      sbH = Math.max(100, Math.round(rect.height || 152));
      sidebarCanvas.width = Math.max(1, Math.round(sbW * dpr));
      sidebarCanvas.height = Math.max(1, Math.round(sbH * dpr));
    }
  };
  resize();
  window.addEventListener("resize", resize);

  // Smooth cursor parallax state
  let targetMouseX = 0;
  let targetMouseY = 0;
  let mouseX = 0;
  let mouseY = 0;
  window.addEventListener(
    "pointermove",
    (e) => {
      targetMouseX = (e.clientX / Math.max(1, width) - 0.5) * 2;
      targetMouseY = (e.clientY / Math.max(1, height) - 0.5) * 2;
    },
    { passive: true }
  );

  const CYCLE_DURATION = 13.2;
  let simTime = 1.9;
  let lastTs = performance.now();

  function clamp01(v) {
    return v < 0 ? 0 : v > 1 ? 1 : v;
  }

  function smoothstep(edge0, edge1, x) {
    const t = clamp01((x - edge0) / (edge1 - edge0));
    return t * t * (3 - 2 * t);
  }

  function easeInOutCubic(x) {
    const t = clamp01(x);
    return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
  }

  function getAppleStateAt(tCycle) {
    let localT = tCycle;
    if (localT >= 13.0) localT -= CYCLE_DURATION;
    if (localT < -0.2 || localT > 6.6) return null;

    const drawIn = easeInOutCubic((localT + 0.18) / 1.55);
    const retractOut = easeInOutCubic((localT - 5.15) / 1.4);
    if (retractOut >= 0.995) return null;

    const p = clamp01((localT + 0.18) / 6.7);
    const bodyFillAlpha = smoothstep(0.42, 0.96, drawIn) * (1 - smoothstep(0.05, 0.65, retractOut));
    const leafVis = smoothstep(0.08, 0.72, drawIn) * (1 - smoothstep(0.45, 0.98, retractOut));

    let arcs;
    if (drawIn < 0.999) {
      arcs = [
        [0.45 - 0.24 * drawIn, 0.45 + 0.26 * drawIn],
        [0.04 - 0.1 * drawIn, 0.04 + 0.17 * drawIn],
        [0.84 - 0.13 * drawIn, 0.84 + 0.11 * drawIn],
      ];
    } else if (retractOut > 0.001) {
      const r1 = easeInOutCubic(retractOut);
      // Starts seamlessly covering [0.12, 0.90] U [0.90, 1.12] == [0, 1] at r1 = 0 with zero pop
      arcs = [
        [0.44 - 0.32 * (1 - r1), 0.44 + 0.46 * (1 - r1)],
        [0.98 - 0.08 * (1 - r1), 0.98 + 0.14 * (1 - r1)],
      ];
    } else {
      arcs = [[0, 1]];
    }

    const leafStart = retractOut > 0.001 ? 0.55 * retractOut : 0.08 * (1 - drawIn);
    const leafEnd = retractOut > 0.001 ? 1.0 - 0.35 * retractOut : 0.08 + 0.92 * drawIn;

    return {
      p,
      drawIn,
      retractOut,
      bodyFillAlpha,
      leafVis,
      arcs,
      leafArc: [leafStart, leafEnd],
      angle: 0.25 + p * Math.PI * 1.95,
    };
  }

  function getFinderStateAt(tCycle) {
    if (tCycle < 6.38 || tCycle > 13.08) return null;

    const localT = tCycle - 6.38;
    const p = clamp01(localT / 6.7);

    const smileDraw = easeInOutCubic(localT / 1.15);
    const eyeDraw = easeInOutCubic((localT - 0.12) / 0.85);
    const noseDraw = easeInOutCubic((localT - 0.18) / 1.75);

    const noseRetract = easeInOutCubic((localT - 5.15) / 1.05);
    const eyeRetract = easeInOutCubic((localT - 5.1) / 0.85);
    const smileRetract = easeInOutCubic((localT - 5.5) / 1.15);

    const noseU0 = noseRetract * 0.88;
    const noseU1 = Math.min(1, noseDraw * 1.0);
    const smileU0 = smileRetract * 0.48;
    const smileU1 = Math.min(1, smileDraw * (1 - smileRetract * 0.42));
    const eyeScale = clamp01(eyeDraw) * (1 - clamp01(eyeRetract));
    const volumeAlpha = smoothstep(0.35, 0.85, noseDraw) * (1 - smoothstep(0.0, 0.65, noseRetract));

    return {
      p,
      localT,
      lightSide: Math.cos(p * Math.PI),
      noseU0,
      noseU1,
      smileU0,
      smileU1,
      eyeScale,
      volumeAlpha,
      noseDraw,
      noseRetract,
    };
  }

  function drawAppleTrimChannel(c, state, strokeStyle, lineWidth, shadowColor, shadowBlur) {
    if (!state) return;
    c.save();
    c.lineCap = "round";
    c.lineJoin = "round";
    c.strokeStyle = strokeStyle;
    c.lineWidth = lineWidth;
    if (shadowBlur > 0) {
      c.shadowColor = shadowColor;
      c.shadowBlur = shadowBlur;
    }
    for (let i = 0; i < state.arcs.length; i++) {
      const [u0, u1] = state.arcs[i];
      if (traceTrimmedPoly(c, APPLE_BODY_POLY, u0, u1, 1)) {
        c.stroke();
      }
    }
    if (state.leafVis > 0.01) {
      const [l0, l1] = state.leafArc;
      if (traceTrimmedPoly(c, APPLE_LEAF_POLY, l0, l1, 1)) {
        c.stroke();
      }
    }
    c.restore();
  }

  function renderAppleAct(c, cx, cy, R, tCycle, palette, isMini) {
    const stNow = getAppleStateAt(tCycle);
    const dtWarp = 0.072;
    const stWarm = getAppleStateAt((tCycle + dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    const stCool = getAppleStateAt((tCycle - dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    if (!stNow && !stWarm && !stCool) return;

    const ref = stNow || stWarm || stCool;
    const lx = Math.cos(ref.angle);
    const ly = Math.sin(ref.angle);
    const scale = R / 470;
    const vis = stNow ? Math.min(1, stNow.drawIn) * (1 - stNow.retractOut) : 0.25;

    c.save();
    c.translate(cx, cy);

    if (!isMini && stNow && stNow.bodyFillAlpha > 0.02) {
      const hx = lx * R * 0.42;
      const hy = ly * R * 0.34;
      const haloGrad = c.createRadialGradient(hx, hy, R * 0.12, hx, hy, R * 1.42);
      haloGrad.addColorStop(0, palette.aura);
      haloGrad.addColorStop(0.45, "rgba(255, 255, 255, 0.05)");
      haloGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.save();
      c.globalAlpha = stNow.bodyFillAlpha;
      c.fillStyle = haloGrad;
      c.beginPath();
      c.arc(hx, hy, R * 1.42, 0, Math.PI * 2);
      c.fill();
      c.restore();
    }

    c.save();
    c.scale(scale, scale);
    c.translate(-407, -515);

    const gSpan = 560;
    const gStartX = 407 - lx * gSpan;
    const gStartY = 515 - ly * gSpan;
    const gEndX = 407 + lx * gSpan;
    const gEndY = 515 + ly * gSpan;

    const makeRimGrad = (alphaPeak, alphaMid, alphaOpposite) => {
      const g = c.createLinearGradient(gStartX, gStartY, gEndX, gEndY);
      g.addColorStop(0, `rgba(${palette.rimRgb}, ${alphaOpposite})`);
      g.addColorStop(0.32, `rgba(${palette.rimRgb}, 0.04)`);
      g.addColorStop(0.66, `rgba(${palette.rimRgb}, ${alphaMid})`);
      g.addColorStop(1, `rgba(255, 255, 255, ${alphaPeak})`);
      return g;
    };

    if (stNow && stNow.bodyFillAlpha > 0.01) {
      const renderClippedPart = (path, alphaMult) => {
        c.save();
        c.globalAlpha = stNow.bodyFillAlpha * alphaMult;
        c.clip(path);
        const coreGrad = c.createLinearGradient(0, 0, 0, 1000);
        coreGrad.addColorStop(0, palette.coreFillTop);
        coreGrad.addColorStop(1, palette.coreFillBottom);
        c.fillStyle = coreGrad;
        c.fillRect(-100, -100, 1020, 1200);

        const innerGrad = c.createLinearGradient(gStartX, gStartY, gEndX, gEndY);
        innerGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0.16)`);
        innerGrad.addColorStop(0.26, "rgba(0, 0, 0, 0)");
        innerGrad.addColorStop(0.68, "rgba(0, 0, 0, 0)");
        innerGrad.addColorStop(0.92, `rgba(${palette.rimRgb}, 0.26)`);
        innerGrad.addColorStop(1, "rgba(255, 255, 255, 0.44)");
        c.fillStyle = innerGrad;
        c.fillRect(-100, -100, 1020, 1200);

        const biteGlow = c.createRadialGradient(690, 520, 10, 690, 520, 220);
        const biteStrength = 0.28 + 0.22 * Math.sin(stNow.p * Math.PI * 1.4);
        biteGlow.addColorStop(0, `rgba(255, 255, 255, ${biteStrength})`);
        biteGlow.addColorStop(0.5, `rgba(${palette.rimRgb}, ${biteStrength * 0.32})`);
        biteGlow.addColorStop(1, "rgba(0, 0, 0, 0)");
        c.fillStyle = biteGlow;
        c.fillRect(-100, -100, 1020, 1200);
        c.restore();
      };
      renderClippedPart(APPLE_BODY_PATH, 1);
      if (stNow.leafVis > 0.05) renderClippedPart(APPLE_LEAF_PATH, stNow.leafVis);
    }

    if (stNow) {
      drawAppleTrimChannel(
        c,
        stNow,
        makeRimGrad(0.56, 0.22, 0.14),
        42,
        `rgba(${palette.rimRgb}, 0.85)`,
        isMini ? 7 : 34 * scale * 4
      );
    }

    // True temporal RGB Timewarp passes (warm leads on draw-in, cool trails on retract-out)
    c.save();
    c.globalCompositeOperation = "lighter";
    if (stWarm) {
      c.save();
      c.translate(lx * 4 + 3, ly * 4 + 2);
      drawAppleTrimChannel(
        c,
        stWarm,
        palette.rgbWarm,
        isMini ? 22 : 18,
        palette.rgbWarm,
        isMini ? 4 : 18
      );
      c.restore();
    }
    if (stCool) {
      c.save();
      c.translate(-lx * 4 - 3, -ly * 4 - 2);
      drawAppleTrimChannel(
        c,
        stCool,
        palette.rgbCool,
        isMini ? 22 : 18,
        palette.rgbCool,
        isMini ? 4 : 18
      );
      c.restore();
    }
    c.restore();

    if (stNow) {
      drawAppleTrimChannel(
        c,
        stNow,
        makeRimGrad(0.98, 0.48 + 0.16 * vis, 0.3),
        isMini ? 22 : 14,
        palette.coreTint,
        isMini ? 4 : 14
      );
    }

    c.restore();
    c.restore();
  }

  function drawFinderEye(c, ex, ey, R, lightSide, eyeScale, palette) {
    if (eyeScale <= 0.01) return;
    const ew = 0.135 * R;
    const eh = 0.195 * R * (0.22 + 0.78 * eyeScale);
    const dir = lightSide >= 0 ? 1 : -1;
    const edgeX = ex + dir * ew * 0.34;
    const tailX = ex - dir * ew * 0.92;

    c.save();
    c.globalAlpha = eyeScale;
    const grad = c.createLinearGradient(tailX, ey, edgeX + dir * 0.02 * R, ey);
    grad.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
    grad.addColorStop(0.44, `rgba(${palette.rimRgb}, 0.09)`);
    grad.addColorStop(0.8, `rgba(${palette.rimRgb}, 0.5)`);
    grad.addColorStop(1, "rgba(255, 255, 255, 0.95)");

    c.beginPath();
    if (dir > 0) {
      c.ellipse(ex - ew * 0.04, ey, ew * 0.46, eh * 0.5, 0, Math.PI * 0.5, Math.PI * 1.5);
      c.lineTo(edgeX, ey - eh * 0.45);
      c.quadraticCurveTo(edgeX + 0.018 * R, ey - eh * 0.45, edgeX + 0.018 * R, ey - eh * 0.34);
      c.lineTo(edgeX + 0.018 * R, ey + eh * 0.34);
      c.quadraticCurveTo(edgeX + 0.018 * R, ey + eh * 0.45, edgeX, ey + eh * 0.45);
    } else {
      c.ellipse(ex + ew * 0.04, ey, ew * 0.46, eh * 0.5, 0, -Math.PI * 0.5, Math.PI * 0.5);
      c.lineTo(edgeX, ey + eh * 0.45);
      c.quadraticCurveTo(edgeX - 0.018 * R, ey + eh * 0.45, edgeX - 0.018 * R, ey + eh * 0.34);
      c.lineTo(edgeX - 0.018 * R, ey - eh * 0.34);
      c.quadraticCurveTo(edgeX - 0.018 * R, ey - eh * 0.45, edgeX, ey - eh * 0.45);
    }
    c.closePath();
    c.fillStyle = grad;
    c.fill();

    c.beginPath();
    c.moveTo(edgeX + dir * 0.01 * R, ey - eh * 0.42);
    c.lineTo(edgeX + dir * 0.01 * R, ey + eh * 0.42);
    c.lineCap = "round";
    c.lineWidth = Math.max(1.1, 0.025 * R);
    c.strokeStyle = "rgba(255, 255, 255, 0.94)";
    c.shadowColor = `rgba(${palette.rimRgb}, 0.88)`;
    c.shadowBlur = 0.13 * R;
    c.stroke();
    c.restore();
  }

  function drawFinderTrimChannel(c, st, R, strokeStyle, lineWidth, shadowColor, shadowBlur) {
    if (!st) return;
    c.save();
    c.lineCap = "round";
    c.lineJoin = "round";
    c.strokeStyle = strokeStyle;
    c.lineWidth = lineWidth;
    if (shadowBlur > 0) {
      c.shadowColor = shadowColor;
      c.shadowBlur = shadowBlur;
    }
    if (traceTrimmedPoly(c, FINDER_NOSE_FULL_POLY, st.noseU0, st.noseU1, R)) {
      c.stroke();
    }
    if (traceTrimmedPoly(c, FINDER_SMILE_POLY, st.smileU0, st.smileU1, R)) {
      c.stroke();
    }
    c.restore();
  }

  function renderFinderAct(c, cx, cy, R, tCycle, palette, isMini) {
    const stNow = getFinderStateAt(tCycle);
    const dtWarp = 0.075;
    const stWarm = getFinderStateAt((tCycle + dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    const stCool = getFinderStateAt((tCycle - dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    if (!stNow && !stWarm && !stCool) return;

    const ref = stNow || stWarm || stCool;

    c.save();
    c.translate(cx, cy);

    if (!isMini && stNow && stNow.volumeAlpha > 0.02) {
      c.save();
      c.globalAlpha = stNow.volumeAlpha;
      const auraR = R * 1.44;
      const auraGrad = c.createRadialGradient(
        ref.lightSide * 0.12 * R,
        0.08 * R,
        0.06 * R,
        0,
        0.08 * R,
        auraR
      );
      auraGrad.addColorStop(0, palette.aura);
      auraGrad.addColorStop(0.5, "rgba(255, 255, 255, 0.025)");
      auraGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = auraGrad;
      c.beginPath();
      c.arc(0, 0.08 * R, auraR, 0, Math.PI * 2);
      c.fill();
      c.restore();
    }

    if (stNow && stNow.volumeAlpha > 0.01) {
      c.save();
      c.globalAlpha = stNow.volumeAlpha;

      c.beginPath();
      c.moveTo(0.125 * R, -0.62 * R);
      c.bezierCurveTo(-0.025 * R, -0.35 * R, -0.105 * R, -0.09 * R, -0.08 * R, 0.1 * R);
      c.quadraticCurveTo(-0.075 * R, 0.16 * R, -0.015 * R, 0.165 * R);
      c.lineTo(0.135 * R, 0.165 * R);
      c.quadraticCurveTo(0.165 * R, 0.165 * R, 0.165 * R, 0.2 * R);
      c.lineTo(0.165 * R, 0.415 * R);
      c.lineTo(-0.16 * R, 0.415 * R);
      c.bezierCurveTo(-0.24 * R, 0.12 * R, -0.19 * R, -0.28 * R, 0.125 * R, -0.62 * R);
      c.closePath();
      const bevelGrad = c.createLinearGradient(-0.22 * R, -0.04 * R, 0.18 * R, 0.1 * R);
      bevelGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
      bevelGrad.addColorStop(0.58, `rgba(${palette.rimRgb}, 0.12)`);
      bevelGrad.addColorStop(0.86, `rgba(${palette.rimRgb}, 0.28)`);
      bevelGrad.addColorStop(1, "rgba(255, 255, 255, 0.42)");
      c.fillStyle = bevelGrad;
      c.fill();

      c.beginPath();
      c.moveTo(-0.43 * R, 0.285 * R);
      c.bezierCurveTo(-0.22 * R, 0.61 * R, 0.22 * R, 0.61 * R, 0.43 * R, 0.285 * R);
      c.bezierCurveTo(0.22 * R, 0.73 * R, -0.22 * R, 0.73 * R, -0.43 * R, 0.285 * R);
      c.closePath();
      const smileVeil = c.createLinearGradient(0, 0.36 * R, 0, 0.72 * R);
      smileVeil.addColorStop(0, `rgba(${palette.rimRgb}, 0.24)`);
      smileVeil.addColorStop(0.5, `rgba(${palette.rimRgb}, 0.09)`);
      smileVeil.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);
      c.fillStyle = smileVeil;
      c.fill();
      c.restore();
    }

    if (stNow && stNow.eyeScale > 0.01) {
      drawFinderEye(c, -0.34 * R, -0.09 * R, R, stNow.lightSide, stNow.eyeScale, palette);
      drawFinderEye(c, 0.34 * R, -0.09 * R, R, stNow.lightSide, stNow.eyeScale, palette);
    }

    c.save();
    c.globalCompositeOperation = "lighter";
    if (stWarm) {
      c.save();
      c.translate(ref.lightSide * 0.01 * R + 0.008 * R, 0.006 * R);
      drawFinderTrimChannel(c, stWarm, R, palette.rgbWarm, Math.max(1.1, 0.03 * R), palette.rgbWarm, 0.14 * R);
      c.restore();
    }
    if (stCool) {
      c.save();
      c.translate(-ref.lightSide * 0.01 * R - 0.008 * R, -0.006 * R);
      drawFinderTrimChannel(c, stCool, R, palette.rgbCool, Math.max(1.1, 0.03 * R), palette.rgbCool, 0.14 * R);
      c.restore();
    }
    c.restore();

    if (stNow) {
      drawFinderTrimChannel(
        c,
        stNow,
        R,
        `rgba(${palette.rimRgb}, 0.26)`,
        Math.max(1.4, 0.042 * R),
        `rgba(${palette.rimRgb}, 0.85)`,
        0.2 * R
      );

      const noseGrad = c.createLinearGradient(0, -0.62 * R, 0, 0.84 * R);
      const peakStop = clamp01(0.24 + 0.42 * stNow.p);
      noseGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0.05)`);
      noseGrad.addColorStop(Math.max(0.05, peakStop - 0.18), `rgba(${palette.rimRgb}, 0.72)`);
      noseGrad.addColorStop(peakStop, palette.coreTint);
      noseGrad.addColorStop(Math.min(0.84, peakStop + 0.24), "rgba(255, 255, 255, 0.86)");
      noseGrad.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);

      c.save();
      c.lineCap = "round";
      c.lineJoin = "round";
      if (traceTrimmedPoly(c, FINDER_NOSE_FULL_POLY, stNow.noseU0, stNow.noseU1, R)) {
        c.lineWidth = Math.max(1.1, 0.023 * R);
        c.strokeStyle = noseGrad;
        c.shadowColor = palette.coreTint;
        c.shadowBlur = 0.09 * R;
        c.stroke();
      }

      const smileGrad = c.createLinearGradient(-0.44 * R, 0.46 * R, 0.44 * R, 0.46 * R);
      const smilePeak = clamp01(0.5 + 0.18 * stNow.lightSide);
      smileGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
      smileGrad.addColorStop(0.2, `rgba(${palette.rimRgb}, 0.58)`);
      smileGrad.addColorStop(smilePeak, palette.coreTint);
      smileGrad.addColorStop(0.8, `rgba(${palette.rimRgb}, 0.58)`);
      smileGrad.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);

      if (traceTrimmedPoly(c, FINDER_SMILE_POLY, stNow.smileU0, stNow.smileU1, R)) {
        c.lineWidth = Math.max(1.1, 0.024 * R);
        c.strokeStyle = smileGrad;
        c.shadowColor = `rgba(${palette.rimRgb}, 0.9)`;
        c.shadowBlur = 0.16 * R;
        c.stroke();
      }
      c.restore();

      if (stNow.noseDraw > 0.05 && stNow.noseDraw < 0.94) {
        const tipPt = samplePolyPoint(FINDER_NOSE_FULL_POLY, stNow.noseU1);
        const tipR = 0.14 * R;
        c.save();
        c.globalCompositeOperation = "lighter";
        const tipGrad = c.createRadialGradient(tipPt.x * R, tipPt.y * R, 0, tipPt.x * R, tipPt.y * R, tipR);
        tipGrad.addColorStop(0, palette.ember);
        tipGrad.addColorStop(0.45, palette.rgbWarm);
        tipGrad.addColorStop(1, "rgba(255, 130, 50, 0)");
        c.fillStyle = tipGrad;
        c.beginPath();
        c.arc(tipPt.x * R, tipPt.y * R, tipR, 0, Math.PI * 2);
        c.fill();
        c.restore();
      }
    }

    c.restore();
  }

  function drawBackdropSequence(c, cx, cy, R, timeSec, palette, isMini = false) {
    const tCycle = ((timeSec % CYCLE_DURATION) + CYCLE_DURATION) % CYCLE_DURATION;
    renderAppleAct(c, cx, cy, R, tCycle, palette, isMini);
    renderFinderAct(c, cx, cy, R, tCycle, palette, isMini);
  }

  const phaseLabelEl = document.getElementById("sidebar-logo-phase");
  let lastPhaseName = "";

  function frame(now) {
    const dt = Math.min(0.05, Math.max(0, (now - lastTs) / 1000));
    lastTs = now;

    if (!document.hidden) {
      if (!motionPaused) {
        simTime += dt;
      }

      mouseX += (targetMouseX - mouseX) * 0.06;
      mouseY += (targetMouseY - mouseY) * 0.06;

      const palette = getMacThemeMeta(currentTheme);

      if (phaseLabelEl) {
        const tCycle = ((simTime % CYCLE_DURATION) + CYCLE_DURATION) % CYCLE_DURATION;
        const activePhase = tCycle < 6.45 || tCycle >= 13.0 ? "Apple Logo" : "Finder";
        if (activePhase !== lastPhaseName) {
          lastPhaseName = activePhase;
          phaseLabelEl.textContent = activePhase;
        }
      }

      if (sidebarCtx && sidebarCanvas) {
        sidebarCtx.save();
        sidebarCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
        sidebarCtx.clearRect(0, 0, sbW, sbH);
        const sbR = Math.min(sbW, sbH) * 0.38;
        drawBackdropSequence(
          sidebarCtx,
          sbW * 0.5 + mouseX * 3.5,
          sbH * 0.5 + mouseY * 2.5,
          sbR,
          simTime,
          palette,
          false
        );
        sidebarCtx.restore();
      }

      if (miniCtx && miniCanvas) {
        miniCtx.clearRect(0, 0, miniCanvas.width, miniCanvas.height);
        drawBackdropSequence(
          miniCtx,
          miniCanvas.width * 0.5,
          miniCanvas.height * 0.51,
          miniCanvas.height * 0.36,
          simTime,
          palette,
          true
        );
      }

      if (showcaseActive && showcaseCtx && showcaseCanvas) {
        showcaseCtx.save();
        showcaseCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
        showcaseCtx.clearRect(0, 0, width, height);
        const bigR = Math.min(width, height) * 0.245;
        drawBackdropSequence(
          showcaseCtx,
          width * 0.5 + mouseX * 14,
          height * 0.46 + mouseY * 10,
          bigR,
          simTime,
          palette,
          false
        );
        showcaseCtx.restore();
      }
    }

    requestAnimationFrame(frame);
  }

  requestAnimationFrame(frame);
}

let linuxExperienceInitialized = false;

function initLinuxExperience() {
  if (linuxExperienceInitialized) return;
  linuxExperienceInitialized = true;

  document.body.classList.add("platform-linux");

  // Swap only Linux-specific descriptive copy while keeping macOS strings untouched
  const themeDescEl = document.getElementById("settings-theme-desc");
  if (themeDescEl) themeDescEl.dataset.i18n = "linux.themeDesc";
  const dockSubEl = document.getElementById("dock-theme-sub");
  if (dockSubEl) dockSubEl.dataset.i18n = "linux.dockSub";
  const showcaseSubEl = document.getElementById("showcase-sub");
  if (showcaseSubEl) showcaseSubEl.dataset.i18n = "linux.showcaseSub";
  const logoBtnEl = document.getElementById("btn-sidebar-logo");
  if (logoBtnEl) logoBtnEl.setAttribute("aria-label", "Linux Tux Dynamic Logo Showcase");
  applyI18n();

  // Restore saved gradient theme immediately (before async settings resolve)
  let initialTheme = currentTheme;
  try {
    const saved = localStorage.getItem("tetherdesk_mac_theme");
    if (saved) initialTheme = saved;
  } catch {
    // ignore
  }
  applyMacTheme(initialTheme, false);

  // Settings theme picker & floating dock theme swatches
  const bindThemeButtons = (selector) => {
    document.querySelectorAll(selector).forEach((btn) => {
      btn.addEventListener("click", () => {
        applyMacTheme(btn.dataset.theme, true);
      });
    });
  };
  bindThemeButtons("#settings-theme-picker .theme-chip");
  bindThemeButtons("#dock-swatches .dock-swatch");

  const cycleTheme = (delta) => {
    const idx = LINUX_THEMES.findIndex((x) => x.id === currentTheme);
    const next = LINUX_THEMES[(idx + delta + LINUX_THEMES.length) % LINUX_THEMES.length];
    applyMacTheme(next.id, true);
  };
  document.getElementById("btn-theme-prev")?.addEventListener("click", () => cycleTheme(-1));
  document.getElementById("btn-theme-next")?.addEventListener("click", () => cycleTheme(1));

  // Showcase mode toggle (fades UI so the glowing Tux ↔ >_ Terminal logo takes center stage).
  // Note: On Linux/WebKitGTK we intentionally omit per-pixel pointermove card glare (--mx/--my)
  // to avoid synchronous getBoundingClientRect() reflows + full-card repaints during cursor motion.
  let showcaseActive = false;
  let syncShowcaseCanvasSize = () => {};
  const setShowcase = (active) => {
    showcaseActive = Boolean(active);
    document.body.classList.toggle("mac-showcase", showcaseActive);
    syncShowcaseCanvasSize();
  };
  document.getElementById("btn-sidebar-logo")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("btn-showcase-toggle")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("btn-showcase-expand")?.addEventListener("click", () => {
    setShowcase(!showcaseActive);
  });
  document.getElementById("mac-showcase-overlay")?.addEventListener("click", () => {
    setShowcase(false);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && showcaseActive) {
      setShowcase(false);
    }
  });

  // Pause / play motion control (respects prefers-reduced-motion)
  let motionPaused = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches || false;
  let windowHidden = document.hidden;
  let windowFocused = typeof document.hasFocus === "function" ? document.hasFocus() : true;
  let needsStaticRedraw = true;
  let rafId = 0;
  let lastTs = performance.now();
  let lastRenderTs = 0;
  let frameCount = 0;

  const scheduleFrame = () => {
    if (!rafId && !windowHidden) {
      lastTs = performance.now();
      rafId = requestAnimationFrame(frame);
    }
  };

  const requestRedraw = () => {
    needsStaticRedraw = true;
    scheduleFrame();
  };

  const syncMotionIcons = () => {
    document.getElementById("icon-motion-pause")?.classList.toggle("hidden", motionPaused);
    document.getElementById("icon-motion-play")?.classList.toggle("hidden", !motionPaused);
  };
  syncMotionIcons();
  document.getElementById("btn-logo-motion")?.addEventListener("click", () => {
    motionPaused = !motionPaused;
    syncMotionIcons();
    requestRedraw();
  });

  // Trigger immediate redraw when theme or showcase changes while paused
  document.querySelectorAll("#settings-theme-picker .theme-chip, #dock-swatches .dock-swatch").forEach((el) => {
    el.addEventListener("click", requestRedraw);
  });
  document.getElementById("btn-theme-prev")?.addEventListener("click", requestRedraw);
  document.getElementById("btn-theme-next")?.addEventListener("click", requestRedraw);
  document.getElementById("btn-sidebar-logo")?.addEventListener("click", requestRedraw);
  document.getElementById("btn-showcase-toggle")?.addEventListener("click", requestRedraw);
  document.getElementById("btn-showcase-expand")?.addEventListener("click", requestRedraw);

  // Pause rendering completely when hidden to tray / minimized; wake instantly on focus/input
  const setHiddenState = (hidden) => {
    windowHidden = Boolean(hidden);
    if (windowHidden && rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    } else if (!windowHidden) {
      requestRedraw();
    }
  };
  document.addEventListener("visibilitychange", () => {
    setHiddenState(document.hidden);
  });
  window.addEventListener("focus", () => {
    windowFocused = true;
    setHiddenState(false);
  });
  window.addEventListener("blur", () => {
    windowFocused = false;
  });
  window.addEventListener("pointerdown", () => {
    if (windowHidden) setHiddenState(false);
  }, { passive: true });
  document.getElementById("btn-win-close")?.addEventListener("click", () => {
    setHiddenState(true);
  });
  document.getElementById("btn-win-min")?.addEventListener("click", () => {
    setHiddenState(true);
  });

  // ===== 60fps LINUX MONOCHROME LIGHT-LINE TUX ↔ >_ TERMINAL RGB TIMEWARP ENGINE =====
  // 13.2s seamless dual-act loop matching macOS aesthetics with Linux-native identity:
  //   Act 1 (0.0s - 6.55s, wraps at 13.0s): Monochrome sculpted light-line Tux Penguin
  //     - 3 synchronized light arcs draw & close the Tux silhouette with warm leading tips
  //     - Theme-adaptive translucent smoked-glass inner volume + orbital rim light + breathing
  //     - Minimalist belly arch, beak contour & specular eye light-points (strictly monochrome)
  //   Act 2 (6.38s - 13.08s): Minimalist glowing Linux terminal prompt `>_`
  //     - Trim-path draw-in of `>` then `_` with warm leading sparks, horizontal sweep & calm cursor breath
  //     - Smooth overlapping handoffs with cool RGB Timewarp trails and zero blank gap
  const showcaseCanvas = document.getElementById("mac-logo-canvas");
  const sidebarCanvas = document.getElementById("mac-sidebar-logo-canvas");
  const miniCanvas = document.getElementById("mac-mini-logo-canvas");
  if (!sidebarCanvas && !showcaseCanvas) return;

  const showcaseCtx = showcaseCanvas ? showcaseCanvas.getContext("2d") : null;
  const sidebarCtx = sidebarCanvas ? sidebarCanvas.getContext("2d") : null;
  const miniCtx = miniCanvas ? miniCanvas.getContext("2d") : null;

  function buildPolylineFromCubics(cubics, stepsPerSeg = 22) {
    const pts = [];
    let totalLen = 0;
    for (let s = 0; s < cubics.length; s++) {
      const [x0, y0, x1, y1, x2, y2, x3, y3] = cubics[s];
      const startStep = s === 0 ? 0 : 1;
      for (let i = startStep; i <= stepsPerSeg; i++) {
        const t = i / stepsPerSeg;
        const mt = 1 - t;
        const x =
          mt * mt * mt * x0 +
          3 * mt * mt * t * x1 +
          3 * mt * t * t * x2 +
          t * t * t * x3;
        const y =
          mt * mt * mt * y0 +
          3 * mt * mt * t * y1 +
          3 * mt * t * t * y2 +
          t * t * t * y3;
        if (pts.length > 0) {
          const prev = pts[pts.length - 1];
          totalLen += Math.hypot(x - prev.x, y - prev.y);
        }
        pts.push({ x, y, len: totalLen });
      }
    }
    const inv = totalLen > 0 ? 1 / totalLen : 1;
    for (let i = 0; i < pts.length; i++) pts[i].u = pts[i].len * inv;
    return pts;
  }

  function buildClosedPathFromCubics(cubics) {
    const p = new Path2D();
    if (cubics.length === 0) return p;
    p.moveTo(cubics[0][0], cubics[0][1]);
    for (let i = 0; i < cubics.length; i++) {
      const [, , x1, y1, x2, y2, x3, y3] = cubics[i];
      p.bezierCurveTo(x1, y1, x2, y2, x3, y3);
    }
    p.closePath();
    return p;
  }

  // Sculpted minimalist Tux penguin outer silhouette (viewBox 0 0 800 1000, centered at 400, 505)
  // Clockwise from top head crown -> right cheek -> neck tuck -> outstretched right flipper ->
  // armpit -> rounded lower flank -> subtle seated double-lobe base -> mirrored left side -> crown
  const TUX_BODY_CUBICS = [
    [400, 118, 492, 118, 540, 178, 540, 260],
    [540, 260, 540, 300, 524, 326, 518, 344],
    [518, 344, 608, 396, 678, 494, 690, 588],
    [690, 588, 694, 622, 662, 634, 616, 602],
    [616, 602, 598, 588, 586, 596, 594, 636],
    [594, 636, 614, 708, 610, 790, 566, 848],
    [566, 848, 534, 890, 466, 896, 400, 882],
    [400, 882, 334, 896, 266, 890, 234, 848],
    [234, 848, 190, 790, 186, 708, 206, 636],
    [206, 636, 214, 596, 202, 588, 184, 602],
    [184, 602, 138, 634, 106, 622, 110, 588],
    [110, 588, 122, 494, 192, 396, 282, 344],
    [282, 344, 276, 326, 260, 300, 260, 260],
    [260, 260, 260, 178, 308, 118, 400, 118],
  ];

  const TUX_BODY_PATH = buildClosedPathFromCubics(TUX_BODY_CUBICS);
  const TUX_BODY_POLY = buildPolylineFromCubics(TUX_BODY_CUBICS, 22);

  // Minimalist Tux belly arch (delicate open teardrop curve inside torso)
  const TUX_BELLY_POLY = buildPolylineFromCubics([
    [274, 774, 232, 646, 272, 438, 400, 438],
    [400, 438, 528, 438, 568, 646, 526, 774],
  ], 28);

  // Minimalist Tux sculpted monochrome beak polyline (open sleek chevron)
  const TUX_BEAK_POLY = buildPolylineFromCubics([
    [358, 298, 376, 326, 390, 338, 400, 340],
    [400, 340, 410, 338, 424, 326, 442, 298],
  ], 18);

  // Act 2: Minimalist Linux Terminal Prompt `>_` in normalized R coordinates
  const TERM_CHEVRON_POLY = buildPolylineFromCubics([
    [-0.46, -0.34, -0.30, -0.22, -0.14, -0.11, -0.01, -0.025],
    [-0.01, -0.025, 0.032, -0.004, 0.032, 0.004, -0.01, 0.025],
    [-0.01, 0.025, -0.14, 0.11, -0.30, 0.22, -0.46, 0.34],
  ], 24);

  const TERM_CURSOR_POLY = buildPolylineFromCubics([
    [0.12, 0.32, 0.26, 0.32, 0.40, 0.32, 0.56, 0.32],
  ], 28);

  function samplePolyPoint(poly, u) {
    const uc = u <= 0 ? 0 : u >= 1 ? 1 : u;
    let lo = 0;
    let hi = poly.length - 1;
    while (lo + 1 < hi) {
      const mid = (lo + hi) >> 1;
      if (poly[mid].u <= uc) lo = mid;
      else hi = mid;
    }
    const a = poly[lo];
    const b = poly[hi];
    const span = b.u - a.u;
    const f = span > 1e-6 ? (uc - a.u) / span : 0;
    return { x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f };
  }

  function traceTrimmedPoly(c, poly, u0, u1, scale = 1) {
    if (u1 - u0 <= 0.001) return false;
    const drawSpan = (a, b) => {
      const s = Math.max(0, Math.min(1, a));
      const e = Math.max(0, Math.min(1, b));
      if (e - s <= 0.001) return;
      const pStart = samplePolyPoint(poly, s);
      c.moveTo(pStart.x * scale, pStart.y * scale);
      for (let i = 0; i < poly.length; i++) {
        const pt = poly[i];
        if (pt.u > s && pt.u < e) {
          c.lineTo(pt.x * scale, pt.y * scale);
        }
      }
      const pEnd = samplePolyPoint(poly, e);
      c.lineTo(pEnd.x * scale, pEnd.y * scale);
    };
    c.beginPath();
    if (u1 <= 1 && u0 >= 0) {
      drawSpan(u0, u1);
    } else if (u0 < 0) {
      drawSpan(u0 + 1, 1);
      drawSpan(0, Math.min(1, u1));
    } else {
      drawSpan(u0, 1);
      drawSpan(0, Math.min(1, u1 - 1));
    }
    return true;
  }

  let width = 1060;
  let height = 700;
  let sbW = 202;
  let sbH = 152;
  let sbDpr = Math.min(window.devicePixelRatio || 1, 1.25);
  let showcaseDpr = Math.min(window.devicePixelRatio || 1, 1.5);

  syncShowcaseCanvasSize = () => {
    if (!showcaseCanvas) return;
    if (showcaseActive) {
      showcaseDpr = Math.min(window.devicePixelRatio || 1, 1.5);
      showcaseCanvas.width = Math.max(1, Math.round(width * showcaseDpr));
      showcaseCanvas.height = Math.max(1, Math.round(height * showcaseDpr));
    } else {
      // Release full-window RGBA backing buffer when not in Showcase mode
      showcaseCanvas.width = 1;
      showcaseCanvas.height = 1;
    }
    needsStaticRedraw = true;
  };

  const resize = () => {
    sbDpr = Math.min(window.devicePixelRatio || 1, 1.25);
    showcaseDpr = Math.min(window.devicePixelRatio || 1, 1.5);
    width = window.innerWidth;
    height = window.innerHeight;
    syncShowcaseCanvasSize();
    if (sidebarCanvas) {
      const rect = sidebarCanvas.getBoundingClientRect();
      sbW = Math.max(140, Math.round(rect.width || 202));
      sbH = Math.max(100, Math.round(rect.height || 152));
      sidebarCanvas.width = Math.max(1, Math.round(sbW * sbDpr));
      sidebarCanvas.height = Math.max(1, Math.round(sbH * sbDpr));
    }
    needsStaticRedraw = true;
  };
  resize();
  requestAnimationFrame(resize);
  let resizeDebounceTimer = 0;
  window.addEventListener("resize", () => {
    clearTimeout(resizeDebounceTimer);
    resizeDebounceTimer = setTimeout(() => {
      resize();
      scheduleFrame();
    }, 120);
  });

  // Pause canvas redraws briefly during active scrolling so WebKitGTK keeps scroll 100% smooth
  let scrollResumeTimer = 0;
  let scrollingActive = false;
  document.querySelector(".content")?.addEventListener(
    "scroll",
    () => {
      scrollingActive = true;
      clearTimeout(scrollResumeTimer);
      scrollResumeTimer = setTimeout(() => {
        scrollingActive = false;
        if (!motionPaused && !windowHidden) scheduleFrame();
      }, 160);
    },
    { passive: true }
  );

  // Smooth cursor parallax state (Linux — zero wakeups when motion is paused)
  let targetMouseX = 0;
  let targetMouseY = 0;
  let mouseX = 0;
  let mouseY = 0;
  window.addEventListener(
    "pointermove",
    (e) => {
      if (motionPaused && !showcaseActive) return;
      targetMouseX = (e.clientX / Math.max(1, width) - 0.5) * 2;
      targetMouseY = (e.clientY / Math.max(1, height) - 0.5) * 2;
      if (windowHidden) setHiddenState(false);
    },
    { passive: true }
  );

  const CYCLE_DURATION = 13.2;
  let simTime = 1.9;

  function clamp01(v) {
    return v < 0 ? 0 : v > 1 ? 1 : v;
  }

  function smoothstep(edge0, edge1, x) {
    const t = clamp01((x - edge0) / (edge1 - edge0));
    return t * t * (3 - 2 * t);
  }

  function easeInOutCubic(x) {
    const t = clamp01(x);
    return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
  }

  function getTuxStateAt(tCycle) {
    let localT = tCycle;
    if (localT >= 13.0) localT -= CYCLE_DURATION;
    if (localT < -0.2 || localT > 6.58) return null;

    const drawIn = easeInOutCubic((localT + 0.18) / 1.55);
    const retractOut = easeInOutCubic((localT - 5.15) / 1.4);
    if (retractOut >= 0.995) return null;

    const p = clamp01((localT + 0.18) / 6.72);
    const bodyFillAlpha = smoothstep(0.42, 0.96, drawIn) * (1 - smoothstep(0.05, 0.65, retractOut));
    const detailIn = smoothstep(0.24, 0.88, drawIn);
    const detailOut = 1 - smoothstep(0.02, 0.62, retractOut);
    const detailVis = detailIn * detailOut;

    let arcs;
    if (drawIn < 0.999) {
      // 3 synchronized light arcs: crown, right flipper/flank, bottom/left arc
      // Union at drawIn = 1: [-0.16, 0.18] U [0.18, 0.53] U [0.53, 0.84] == [0, 1] seamlessly
      arcs = [
        [0.0 - 0.16 * drawIn, 0.0 + 0.18 * drawIn],
        [0.35 - 0.17 * drawIn, 0.35 + 0.18 * drawIn],
        [0.685 - 0.155 * drawIn, 0.685 + 0.155 * drawIn],
      ];
    } else if (retractOut > 0.001) {
      const r1 = easeInOutCubic(retractOut);
      // Union at r1 = 0: [0.12, 0.86] U [0.86, 1.12] == [0, 1] seamlessly with zero pop
      arcs = [
        [0.49 - 0.37 * (1 - r1), 0.49 + 0.37 * (1 - r1)],
        [0.99 - 0.13 * (1 - r1), 0.99 + 0.13 * (1 - r1)],
      ];
    } else {
      arcs = [[0, 1]];
    }

    const bellyHalf = 0.5 * detailVis;
    const bellyArc = [0.5 - bellyHalf, 0.5 + bellyHalf];
    const beakStart = retractOut > 0.001 ? 0.5 * (1 - detailOut) : 0.0;
    const beakEnd = retractOut > 0.001 ? 1.0 - 0.5 * (1 - detailOut) : detailIn;
    const eyeVis = smoothstep(0.45, 0.95, drawIn) * (1 - smoothstep(0.0, 0.45, retractOut));
    const breath = 1 + 0.013 * Math.sin(p * Math.PI * 2) * bodyFillAlpha;

    return {
      p,
      drawIn,
      retractOut,
      bodyFillAlpha,
      detailVis,
      eyeVis,
      breath,
      arcs,
      bellyArc,
      beakArc: [beakStart, beakEnd],
      angle: 0.25 + p * Math.PI * 1.95,
    };
  }

  function getTerminalStateAt(tCycle) {
    if (tCycle < 6.38 || tCycle > 13.08) return null;

    const localT = tCycle - 6.38;
    const p = clamp01(localT / 6.7);

    const chevronDraw = easeInOutCubic(localT / 1.15);
    const cursorDraw = easeInOutCubic((localT - 0.3) / 0.98);

    const chevronRetract = easeInOutCubic((localT - 5.12) / 1.22);
    const cursorRetract = easeInOutCubic((localT - 5.45) / 1.18);

    const chevronU0 = chevronRetract * 0.96;
    const chevronU1 = Math.min(1, chevronDraw);
    const cursorU0 = cursorRetract * 0.96;
    const cursorU1 = Math.min(1, cursorDraw);

    const volumeAlpha =
      smoothstep(0.35, 0.9, chevronDraw) * (1 - smoothstep(0.0, 0.6, chevronRetract));
    const cruiseFactor =
      smoothstep(0.85, 1.0, cursorDraw) * (1 - smoothstep(0.0, 0.25, cursorRetract));
    const cursorBreath = 1 - cruiseFactor * 0.32 * (0.5 - 0.5 * Math.cos((localT - 1.3) * 3.1));

    return {
      p,
      localT,
      lightSide: -Math.cos(p * Math.PI),
      chevronU0,
      chevronU1,
      cursorU0,
      cursorU1,
      chevronDraw,
      cursorDraw,
      chevronRetract,
      cursorRetract,
      volumeAlpha,
      cursorBreath,
    };
  }

  function drawTuxTrimChannel(c, state, strokeStyle, lineWidth, shadowColor, shadowBlur, includeDetails) {
    if (!state) return;
    c.save();
    c.lineCap = "round";
    c.lineJoin = "round";
    c.strokeStyle = strokeStyle;
    c.lineWidth = lineWidth;
    if (shadowBlur > 0) {
      c.shadowColor = shadowColor;
      c.shadowBlur = shadowBlur;
    }
    for (let i = 0; i < state.arcs.length; i++) {
      const [u0, u1] = state.arcs[i];
      if (traceTrimmedPoly(c, TUX_BODY_POLY, u0, u1, 1)) {
        c.stroke();
      }
    }
    if (includeDetails && state.detailVis > 0.02) {
      c.lineWidth = lineWidth * 0.72;
      const [b0, b1] = state.bellyArc;
      if (traceTrimmedPoly(c, TUX_BELLY_POLY, b0, b1, 1)) {
        c.stroke();
      }
      c.lineWidth = lineWidth * 0.76;
      const [k0, k1] = state.beakArc;
      if (traceTrimmedPoly(c, TUX_BEAK_POLY, k0, k1, 1)) {
        c.stroke();
      }
    }
    c.restore();
  }

  function drawTuxEyePoint(c, ex, ey, eyeVis, lx, palette, isMini) {
    if (eyeVis <= 0.02) return;
    const shimmer = 0.72 + 0.28 * clamp01(0.5 + (ex < 400 ? -lx : lx) * 0.55);
    c.save();
    c.globalAlpha = eyeVis * shimmer;

    if (!isMini) {
      const halo = c.createRadialGradient(ex, ey, 2, ex, ey, 38);
      halo.addColorStop(0, "rgba(255, 255, 255, 0.72)");
      halo.addColorStop(0.38, `rgba(${palette.rimRgb}, 0.24)`);
      halo.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = halo;
      c.beginPath();
      c.arc(ex, ey, 38, 0, Math.PI * 2);
      c.fill();
    }

    // Sculpted minimalist specular light-droplet (zero cartoon ring, zero CPU shadowBlur)
    const rx = isMini ? 13 : 9.5;
    const ry = isMini ? 17 : 13.5;
    const eyeGrad = c.createRadialGradient(ex + lx * 2.5, ey - 3, 1, ex, ey, ry * 1.15);
    eyeGrad.addColorStop(0, "rgba(255, 255, 255, 0.98)");
    eyeGrad.addColorStop(0.55, `rgba(${palette.rimRgb}, 0.72)`);
    eyeGrad.addColorStop(1, `rgba(${palette.rimRgb}, 0.14)`);
    c.fillStyle = eyeGrad;
    c.beginPath();
    c.ellipse(ex, ey, rx, ry, 0, 0, Math.PI * 2);
    c.fill();
    c.restore();
  }

  function renderLinuxTuxAct(c, cx, cy, R, tCycle, palette, isMini) {
    const stNow = getTuxStateAt(tCycle);
    const dtWarp = 0.072;
    const stWarm = getTuxStateAt((tCycle + dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    const stCool = getTuxStateAt((tCycle - dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    if (!stNow && !stWarm && !stCool) return;

    const ref = stNow || stWarm || stCool;
    const lx = Math.cos(ref.angle);
    const ly = Math.sin(ref.angle);
    const scale = (R / 465) * (isMini ? 1 : ref.breath);
    const vis = stNow ? Math.min(1, stNow.drawIn) * (1 - stNow.retractOut) : 0.25;

    c.save();
    c.translate(cx, cy);

    if (!isMini && stNow && stNow.bodyFillAlpha > 0.02) {
      const hx = lx * R * 0.4;
      const hy = ly * R * 0.34;
      const haloGrad = c.createRadialGradient(hx, hy, R * 0.12, hx, hy, R * 1.42);
      haloGrad.addColorStop(0, palette.aura);
      haloGrad.addColorStop(0.45, "rgba(255, 255, 255, 0.045)");
      haloGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.save();
      c.globalAlpha = stNow.bodyFillAlpha;
      c.fillStyle = haloGrad;
      c.beginPath();
      c.arc(hx, hy, R * 1.42, 0, Math.PI * 2);
      c.fill();
      c.restore();
    }

    c.save();
    c.scale(scale, scale);
    c.translate(-400, -505);

    const gSpan = 560;
    const gStartX = 400 - lx * gSpan;
    const gStartY = 505 - ly * gSpan;
    const gEndX = 400 + lx * gSpan;
    const gEndY = 505 + ly * gSpan;

    const makeRimGrad = (alphaPeak, alphaMid, alphaOpposite) => {
      const g = c.createLinearGradient(gStartX, gStartY, gEndX, gEndY);
      g.addColorStop(0, `rgba(${palette.rimRgb}, ${alphaOpposite})`);
      g.addColorStop(0.32, `rgba(${palette.rimRgb}, 0.03)`);
      g.addColorStop(0.66, `rgba(${palette.rimRgb}, ${alphaMid})`);
      g.addColorStop(1, `rgba(255, 255, 255, ${alphaPeak})`);
      return g;
    };

    // Faint translucent smoked-glass inner core (allows backdrop gradient to shine through)
    if (stNow && stNow.bodyFillAlpha > 0.01) {
      c.save();
      c.globalAlpha = stNow.bodyFillAlpha;
      c.clip(TUX_BODY_PATH);

      const coreGrad = c.createLinearGradient(0, 80, 0, 920);
      coreGrad.addColorStop(0, palette.coreFillTop);
      coreGrad.addColorStop(1, palette.coreFillBottom);
      c.fillStyle = coreGrad;
      c.fillRect(0, 0, 820, 1020);

      const innerGrad = c.createLinearGradient(gStartX, gStartY, gEndX, gEndY);
      innerGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0.16)`);
      innerGrad.addColorStop(0.28, "rgba(0, 0, 0, 0)");
      innerGrad.addColorStop(0.68, "rgba(0, 0, 0, 0)");
      innerGrad.addColorStop(0.92, `rgba(${palette.rimRgb}, 0.25)`);
      innerGrad.addColorStop(1, "rgba(255, 255, 255, 0.42)");
      c.fillStyle = innerGrad;
      c.fillRect(0, 0, 820, 1020);

      // Subtle luminous glass sheen inside the minimalist belly contour
      const bellySheen = c.createRadialGradient(400 + lx * 36, 615 + ly * 24, 24, 400, 625, 240);
      const sheenStrength = 0.15 + 0.08 * Math.sin(stNow.p * Math.PI * 1.6);
      bellySheen.addColorStop(0, `rgba(255, 255, 255, ${sheenStrength})`);
      bellySheen.addColorStop(0.55, `rgba(${palette.rimRgb}, ${sheenStrength * 0.34})`);
      bellySheen.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = bellySheen;
      c.fillRect(0, 0, 820, 1020);

      c.restore();
    }

    // Multi-tier concentric optical bloom (replaces expensive CPU shadowBlur on WebKitGTK)
    if (stNow) {
      if (!isMini) {
        drawTuxTrimChannel(c, stNow, makeRimGrad(0.14, 0.06, 0.03), 58, null, 0, false);
      }
      drawTuxTrimChannel(c, stNow, makeRimGrad(0.32, 0.13, 0.07), isMini ? 36 : 30, null, 0, false);
    }

    // True temporal RGB Timewarp passes (warm leads on draw-in, cool trails on retract-out)
    c.save();
    c.globalCompositeOperation = "lighter";
    if (stWarm) {
      c.save();
      c.translate(lx * 4 + 3, ly * 4 + 2);
      drawTuxTrimChannel(c, stWarm, palette.rgbWarm, isMini ? 22 : 18, null, 0, true);
      c.restore();
    }
    if (stCool) {
      c.save();
      c.translate(-lx * 4 - 3, -ly * 4 - 2);
      drawTuxTrimChannel(c, stCool, palette.rgbCool, isMini ? 22 : 18, null, 0, true);
      c.restore();
    }
    c.restore();

    // Crisp core orbital rim highlight
    if (stNow) {
      drawTuxTrimChannel(
        c,
        stNow,
        makeRimGrad(0.98, 0.44 + 0.16 * vis, 0.2),
        isMini ? 21 : 12,
        null,
        0,
        false
      );

      // Refined internal belly arch (fades gently toward base) & minimalist beak chevron
      if (stNow.detailVis > 0.02) {
        c.save();
        c.lineCap = "round";
        c.lineJoin = "round";

        const [b0, b1] = stNow.bellyArc;
        if (traceTrimmedPoly(c, TUX_BELLY_POLY, b0, b1, 1)) {
          const bellyGrad = c.createLinearGradient(400, 434, 400, 780);
          bellyGrad.addColorStop(0, `rgba(255, 255, 255, ${0.78 * stNow.detailVis})`);
          bellyGrad.addColorStop(0.55, `rgba(${palette.rimRgb}, ${0.42 * stNow.detailVis})`);
          bellyGrad.addColorStop(1, `rgba(${palette.rimRgb}, 0.04)`);
          if (!isMini) {
            c.strokeStyle = `rgba(${palette.rimRgb}, ${0.14 * stNow.detailVis})`;
            c.lineWidth = 22;
            c.stroke();
          }
          c.strokeStyle = bellyGrad;
          c.lineWidth = isMini ? 13 : 8.5;
          c.stroke();
        }

        const [k0, k1] = stNow.beakArc;
        if (traceTrimmedPoly(c, TUX_BEAK_POLY, k0, k1, 1)) {
          if (!isMini) {
            c.strokeStyle = `rgba(${palette.rimRgb}, ${0.18 * stNow.detailVis})`;
            c.lineWidth = 22;
            c.stroke();
          }
          c.strokeStyle = makeRimGrad(0.92, 0.56, 0.36);
          c.lineWidth = isMini ? 14 : 8.5;
          c.stroke();
        }

        c.restore();
      }

      // Minimalist monochrome eye light-points
      if (stNow.eyeVis > 0.02) {
        drawTuxEyePoint(c, 344, 246, stNow.eyeVis, lx, palette, isMini);
        drawTuxEyePoint(c, 456, 246, stNow.eyeVis, lx, palette, isMini);
      }

      // Warm luminous pen-tip sparks while the 3 draw-in arcs sweep out
      if (!isMini && stNow.drawIn > 0.04 && stNow.drawIn < 0.96) {
        c.save();
        c.globalCompositeOperation = "lighter";
        for (let i = 0; i < stNow.arcs.length; i++) {
          const [, uEnd] = stNow.arcs[i];
          const uWrapped = ((uEnd % 1) + 1) % 1;
          const pt = samplePolyPoint(TUX_BODY_POLY, uWrapped);
          const sparkR = 54;
          const sg = c.createRadialGradient(pt.x, pt.y, 0, pt.x, pt.y, sparkR);
          sg.addColorStop(0, palette.ember);
          sg.addColorStop(0.45, palette.rgbWarm);
          sg.addColorStop(1, "rgba(255, 130, 50, 0)");
          c.fillStyle = sg;
          c.beginPath();
          c.arc(pt.x, pt.y, sparkR, 0, Math.PI * 2);
          c.fill();
        }
        c.restore();
      }
    }

    c.restore();
    c.restore();
  }

  function drawTerminalTrimChannel(c, st, R, strokeStyle, lineWidth, shadowColor, shadowBlur) {
    if (!st) return;
    c.save();
    c.lineCap = "round";
    c.lineJoin = "round";
    c.strokeStyle = strokeStyle;
    c.lineWidth = lineWidth;
    if (shadowBlur > 0) {
      c.shadowColor = shadowColor;
      c.shadowBlur = shadowBlur;
    }
    if (traceTrimmedPoly(c, TERM_CHEVRON_POLY, st.chevronU0, st.chevronU1, R)) {
      c.stroke();
    }
    if (traceTrimmedPoly(c, TERM_CURSOR_POLY, st.cursorU0, st.cursorU1, R)) {
      c.stroke();
    }
    c.restore();
  }

  function renderLinuxTerminalAct(c, cx, cy, R, tCycle, palette, isMini) {
    const stNow = getTerminalStateAt(tCycle);
    const dtWarp = 0.075;
    const stWarm = getTerminalStateAt((tCycle + dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    const stCool = getTerminalStateAt((tCycle - dtWarp + CYCLE_DURATION) % CYCLE_DURATION);
    if (!stNow && !stWarm && !stCool) return;

    const ref = stNow || stWarm || stCool;

    c.save();
    c.translate(cx, cy);

    if (!isMini && stNow && stNow.volumeAlpha > 0.02) {
      c.save();
      c.globalAlpha = stNow.volumeAlpha;
      const auraR = R * 1.4;
      const auraGrad = c.createRadialGradient(
        ref.lightSide * 0.22 * R,
        0.04 * R,
        0.06 * R,
        0,
        0.04 * R,
        auraR
      );
      auraGrad.addColorStop(0, palette.aura);
      auraGrad.addColorStop(0.5, "rgba(255, 255, 255, 0.025)");
      auraGrad.addColorStop(1, "rgba(0, 0, 0, 0)");
      c.fillStyle = auraGrad;
      c.beginPath();
      c.arc(0, 0.04 * R, auraR, 0, Math.PI * 2);
      c.fill();
      c.restore();
    }

    // Subtle sculpted glass light bevel behind `>` and soft reflection veil under `_`
    if (stNow && stNow.volumeAlpha > 0.01) {
      c.save();
      c.globalAlpha = stNow.volumeAlpha;

      c.beginPath();
      c.moveTo(-0.46 * R, -0.34 * R);
      c.lineTo(0.02 * R, 0);
      c.lineTo(-0.46 * R, 0.34 * R);
      c.lineTo(-0.62 * R, 0.22 * R);
      c.lineTo(-0.28 * R, 0);
      c.lineTo(-0.62 * R, -0.22 * R);
      c.closePath();
      const chevBevel = c.createLinearGradient(-0.6 * R, 0, 0.04 * R, 0);
      chevBevel.addColorStop(0, `rgba(${palette.rimRgb}, 0)`);
      chevBevel.addColorStop(0.62, `rgba(${palette.rimRgb}, 0.1)`);
      chevBevel.addColorStop(0.9, `rgba(${palette.rimRgb}, 0.26)`);
      chevBevel.addColorStop(1, "rgba(255, 255, 255, 0.38)");
      c.fillStyle = chevBevel;
      c.fill();

      c.beginPath();
      c.rect(0.11 * R, 0.32 * R, 0.46 * R, 0.22 * R);
      const cursorVeil = c.createLinearGradient(0, 0.32 * R, 0, 0.54 * R);
      cursorVeil.addColorStop(0, `rgba(${palette.rimRgb}, ${0.24 * stNow.cursorBreath})`);
      cursorVeil.addColorStop(0.5, `rgba(${palette.rimRgb}, ${0.08 * stNow.cursorBreath})`);
      cursorVeil.addColorStop(1, `rgba(${palette.rimRgb}, 0)`);
      c.fillStyle = cursorVeil;
      c.fill();

      c.restore();
    }

    // Temporal RGB Timewarp passes (zero CPU shadowBlur)
    c.save();
    c.globalCompositeOperation = "lighter";
    if (stWarm) {
      c.save();
      c.translate(ref.lightSide * 0.012 * R + 0.008 * R, 0.006 * R);
      drawTerminalTrimChannel(c, stWarm, R, palette.rgbWarm, Math.max(1.2, 0.04 * R), null, 0);
      c.restore();
    }
    if (stCool) {
      c.save();
      c.translate(-ref.lightSide * 0.012 * R - 0.008 * R, -0.006 * R);
      drawTerminalTrimChannel(c, stCool, R, palette.rgbCool, Math.max(1.2, 0.04 * R), null, 0);
      c.restore();
    }
    c.restore();

    if (stNow) {
      // Multi-tier concentric feathered glow passes (replaces heavy CPU shadowBlur)
      if (!isMini) {
        drawTerminalTrimChannel(c, stNow, R, `rgba(${palette.rimRgb}, 0.045)`, Math.max(3, 0.145 * R), null, 0);
        drawTerminalTrimChannel(c, stNow, R, `rgba(${palette.rimRgb}, 0.09)`, Math.max(2.2, 0.09 * R), null, 0);
      }
      drawTerminalTrimChannel(c, stNow, R, `rgba(${palette.rimRgb}, 0.2)`, Math.max(1.6, 0.054 * R), null, 0);

      // Left-to-right sweeping highlight across `>` and calm breathing `_`
      const sweepPeak = clamp01(0.18 + 0.64 * stNow.p);
      const promptGrad = c.createLinearGradient(-0.48 * R, -0.2 * R, 0.58 * R, 0.28 * R);
      promptGrad.addColorStop(0, `rgba(${palette.rimRgb}, 0.34)`);
      promptGrad.addColorStop(Math.max(0.05, sweepPeak - 0.2), `rgba(${palette.rimRgb}, 0.76)`);
      promptGrad.addColorStop(sweepPeak, palette.coreTint);
      promptGrad.addColorStop(Math.min(0.95, sweepPeak + 0.22), "rgba(255, 255, 255, 0.84)");
      promptGrad.addColorStop(1, `rgba(${palette.rimRgb}, 0.36)`);

      c.save();
      c.lineCap = "round";
      c.lineJoin = "round";

      if (traceTrimmedPoly(c, TERM_CHEVRON_POLY, stNow.chevronU0, stNow.chevronU1, R)) {
        c.lineWidth = Math.max(1.25, isMini ? 0.062 * R : 0.032 * R);
        c.strokeStyle = promptGrad;
        c.stroke();
      }

      if (traceTrimmedPoly(c, TERM_CURSOR_POLY, stNow.cursorU0, stNow.cursorU1, R)) {
        c.save();
        c.globalAlpha = stNow.cursorBreath;
        c.lineWidth = Math.max(1.25, isMini ? 0.062 * R : 0.032 * R);
        c.strokeStyle = promptGrad;
        c.stroke();
        c.restore();
      }
      c.restore();

      // Warm leading pen-tip sparks during `>` and `_` draw-in
      if (!isMini) {
        const drawTipSpark = (poly, uVal) => {
          const tipPt = samplePolyPoint(poly, uVal);
          const tipR = 0.13 * R;
          c.save();
          c.globalCompositeOperation = "lighter";
          const tipGrad = c.createRadialGradient(
            tipPt.x * R,
            tipPt.y * R,
            0,
            tipPt.x * R,
            tipPt.y * R,
            tipR
          );
          tipGrad.addColorStop(0, palette.ember);
          tipGrad.addColorStop(0.45, palette.rgbWarm);
          tipGrad.addColorStop(1, "rgba(255, 130, 50, 0)");
          c.fillStyle = tipGrad;
          c.beginPath();
          c.arc(tipPt.x * R, tipPt.y * R, tipR, 0, Math.PI * 2);
          c.fill();
          c.restore();
        };
        if (stNow.chevronDraw > 0.05 && stNow.chevronDraw < 0.94) {
          drawTipSpark(TERM_CHEVRON_POLY, stNow.chevronU1);
        }
        if (stNow.cursorDraw > 0.05 && stNow.cursorDraw < 0.94) {
          drawTipSpark(TERM_CURSOR_POLY, stNow.cursorU1);
        }
      }
    }

    c.restore();
  }

  function drawLinuxSequence(c, cx, cy, R, timeSec, palette, isMini = false) {
    const tCycle = ((timeSec % CYCLE_DURATION) + CYCLE_DURATION) % CYCLE_DURATION;
    renderLinuxTuxAct(c, cx, cy, R, tCycle, palette, isMini);
    renderLinuxTerminalAct(c, cx, cy, R, tCycle, palette, isMini);
  }

  function frame(now) {
    rafId = 0;
    if (windowHidden || document.hidden) return;

    // Yield main thread & compositor completely while the user is scrolling
    if (scrollingActive && !needsStaticRedraw) {
      return;
    }

    const dt = Math.min(0.05, Math.max(0, (now - lastTs) / 1000));
    lastTs = now;

    // WebKitGTK-friendly frame pacing: smooth 30fps when focused/showcase, 5fps when unfocused
    const minIntervalMs = windowFocused || showcaseActive ? 33 : 200;
    if (!needsStaticRedraw && now - lastRenderTs < minIntervalMs) {
      rafId = requestAnimationFrame(frame);
      return;
    }
    lastRenderTs = now;

    if (!motionPaused) {
      simTime += dt;
    }

    const dxMouse = targetMouseX - mouseX;
    const dyMouse = targetMouseY - mouseY;
    mouseX += dxMouse * 0.1;
    mouseY += dyMouse * 0.1;
    const mouseSettled = Math.abs(dxMouse) < 0.004 && Math.abs(dyMouse) < 0.004;

    const palette = getLinuxThemeMeta(currentTheme);

    // Skip sidebar canvas while Showcase mode hides the sidebar (opacity: 0)
    if (!showcaseActive && sidebarCtx && sidebarCanvas) {
      sidebarCtx.save();
      sidebarCtx.setTransform(sbDpr, 0, 0, sbDpr, 0, 0);
      sidebarCtx.clearRect(0, 0, sbW, sbH);
      const sbR = Math.min(sbW, sbH) * 0.39;
      drawLinuxSequence(
        sidebarCtx,
        sbW * 0.5 + mouseX * 3.5,
        sbH * 0.5 + mouseY * 2.5,
        sbR,
        simTime,
        palette,
        false
      );
      sidebarCtx.restore();
    }

    if (miniCtx && miniCanvas && (needsStaticRedraw || (frameCount & 3) === 0)) {
      miniCtx.clearRect(0, 0, miniCanvas.width, miniCanvas.height);
      drawLinuxSequence(
        miniCtx,
        miniCanvas.width * 0.5,
        miniCanvas.height * 0.51,
        miniCanvas.height * 0.38,
        simTime,
        palette,
        true
      );
    }
    frameCount += 1;

    if (showcaseActive && showcaseCtx && showcaseCanvas) {
      showcaseCtx.save();
      showcaseCtx.setTransform(showcaseDpr, 0, 0, showcaseDpr, 0, 0);
      showcaseCtx.clearRect(0, 0, width, height);
      const bigR = Math.min(width, height) * 0.245;
      drawLinuxSequence(
        showcaseCtx,
        width * 0.5 + mouseX * 14,
        height * 0.46 + mouseY * 10,
        bigR,
        simTime,
        palette,
        false
      );
      showcaseCtx.restore();
    }

    needsStaticRedraw = false;
    if (!motionPaused || (showcaseActive && !mouseSettled)) {
      rafId = requestAnimationFrame(frame);
    }
  }

  scheduleFrame();
}

async function initPlatformChrome() {
  // Fast browser/platform detection so glass stage renders without flicker
  const ua = navigator.platform || navigator.userAgent || "";
  const uaMac = /Mac/i.test(ua);
  const uaLinux = /Linux|X11/i.test(ua) && !/Android/i.test(navigator.userAgent || "");

  if (!invoke) {
    if (uaMac) initMacExperience();
    else if (uaLinux) initLinuxExperience();
    return;
  }

  try {
    const info = await invoke("get_platform_info");
    if (info?.os === "macos") {
      initMacExperience();
      return;
    }
    if (info?.os === "linux") {
      initLinuxExperience();
    }
    if (!info || !info.custom_titlebar) return;

    document.body.classList.add("platform-linux");

    document.getElementById("btn-win-min")?.addEventListener("click", () => {
      invoke("window_minimize").catch(() => {});
    });

    document.getElementById("btn-win-max")?.addEventListener("click", async () => {
      try {
        const maximized = await invoke("window_toggle_maximize");
        updateMaximizeIcon(maximized);
      } catch {
        // ignore
      }
    });

    document.getElementById("btn-win-close")?.addEventListener("click", () => {
      invoke("window_close").catch(() => {});
    });

    let maxSyncTimer = 0;
    const syncMaximizeState = () => {
      const win = window.__TAURI__?.window?.getCurrentWindow?.();
      if (win?.isMaximized) {
        win.isMaximized().then(updateMaximizeIcon).catch(() => {});
      }
    };
    window.addEventListener("resize", () => {
      clearTimeout(maxSyncTimer);
      maxSyncTimer = setTimeout(syncMaximizeState, 120);
    });
    syncMaximizeState();

    const RESIZE_DIR_MAP = {
      n: "North",
      s: "South",
      e: "East",
      w: "West",
      ne: "NorthEast",
      nw: "NorthWest",
      se: "SouthEast",
      sw: "SouthWest",
    };

    document.querySelectorAll(".linux-resize-handle").forEach((handle) => {
      handle.addEventListener("mousedown", (e) => {
        if (e.button !== 0) return;
        const direction = RESIZE_DIR_MAP[handle.dataset.resizeDir];
        const win = window.__TAURI__?.window?.getCurrentWindow?.();
        if (direction && win?.startResizeDragging) {
          e.preventDefault();
          win.startResizeDragging(direction).catch(() => {});
        }
      });
    });
  } catch {
    if (uaMac) initMacExperience();
    else if (uaLinux) initLinuxExperience();
  }
}

// Boot
applyI18n();
initPlatformChrome();
loadSettings();
refreshOverview(false);
setInterval(() => {
  if (!document.hidden) refreshOverview(false);
}, 5000);
document.addEventListener("visibilitychange", () => {
  if (!document.hidden) refreshOverview(false);
});
