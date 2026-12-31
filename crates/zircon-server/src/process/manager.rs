//! Launches and supervises a Minecraft server subprocess.
//!
//! Supports two wiring styles:
//! * the legacy single-server layout, derived from `ConfigService`
//!   (`<data>/server`, global `mcPort`);
//! * isolated Zircon instances, derived from an `InstanceConfig` whose server
//!   lives in `<data>/instances/<id>/server` and binds its own internal port.
//!
//! The server is told to bind the internal port (`server-port`) on loopback
//! only, so the TCP multiplexer on the public port can proxy to it. stdout is
//! piped to a `ConsoleStreamHandler` and commands can be written back to the
//! process stdin.
//!
//! Port of `com.mcmanager.server.process.MinecraftProcessManager`.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;

use tokio::io::AsyncWriteExt;
use zircon_core::model::{InstanceConfig, ModLoaderInfo, ModLoaderType};

use crate::config::{ConfigService, ServerProperties};
use crate::installer;
use crate::process::console::ConsoleStreamHandler;
use crate::process::driver::{ProcessDriver, ProcessLaunchOptions, ProcessLimits};

/// Detects the expected Java runtime version based on Minecraft release number.
///
/// Supports both legacy `1.<minor>[.<patch>]` releases (1.16→8, 1.17–1.20.4→17,
/// 1.20.5–1.21.x→21) and Mojang's year-based `26.x+` releases (→25).
pub fn detect_java_version(mc_version: &str) -> u8 {
    let parts: Vec<&str> = mc_version.trim().split('.').collect();
    let parse_leading_u32 = |s: &str| -> Option<u32> {
        let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            None
        } else {
            digits.parse::<u32>().ok()
        }
    };

    if let Some(major) = parts.first().and_then(|s| parse_leading_u32(s)) {
        if major >= 26 {
            return 25;
        }
        if major == 1 && parts.len() >= 2 {
            if let Some(minor) = parse_leading_u32(parts[1]) {
                if minor <= 16 {
                    return 8;
                } else if minor <= 20 {
                    if minor == 20 && parts.len() >= 3 {
                        if let Some(patch) = parse_leading_u32(parts[2]) {
                            if patch >= 5 {
                                return 21;
                            }
                        }
                    }
                    return 17;
                } else {
                    return 21;
                }
            }
        }
    }
    21
}

/// Immutable launch description captured at construction time.
#[derive(Debug, Clone)]
struct LaunchContext {
    instance_id: String,
    server_dir: PathBuf,
    server_jar: PathBuf,
    mods_dir: PathBuf,
    installer_cache_dir: PathBuf,
    minecraft_version: String,
    loader_info: ModLoaderInfo,
    java_args: String,
    mc_port: i32,
    public_port: i32,
}

/// Shared mutable process state.
struct ProcessInner {
    running: bool,
    pid: Option<u32>,
    stop_requested: bool,
    exit_code: i32,
    start_time: Option<std::time::SystemTime>,
    spawned_instant: Option<std::time::Instant>,
    crashed_needs_intervention: bool,
    stdin: Option<Arc<tokio::sync::Mutex<tokio::process::ChildStdin>>>,
}

/// Errors raised by process management.
#[derive(Debug)]
pub enum ProcessError {
    AlreadyRunning,
    NotRunning,
    Install(String),
    Io(std::io::Error),
}

impl fmt::Display for ProcessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProcessError::AlreadyRunning => write!(f, "Server is already running"),
            ProcessError::NotRunning => write!(f, "Server is not running"),
            ProcessError::Install(m) => write!(f, "{m}"),
            ProcessError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ProcessError {}

impl From<std::io::Error> for ProcessError {
    fn from(e: std::io::Error) -> Self {
        ProcessError::Io(e)
    }
}

/// Launches and supervises one Minecraft server subprocess or container.
pub struct MinecraftProcessManager {
    context: LaunchContext,
    console: Arc<ConsoleStreamHandler>,
    inner: Arc<Mutex<ProcessInner>>,
    watchdog: Arc<Mutex<crate::process::watchdog::WatchdogCircuitBreaker>>,
    /// Set when the wrapper requests a force kill (graceful stop timed out).
    kill_tx: tokio::sync::watch::Sender<bool>,
    driver: Option<Arc<dyn ProcessDriver>>,
}

impl MinecraftProcessManager {
    /// Legacy single-server wiring (existing tests and controllers keep working).
    pub fn legacy(config: Arc<ConfigService>, console: Arc<ConsoleStreamHandler>) -> Self {
        let cfg = config.get_config();
        Self::new_from_context(
            LaunchContext {
                instance_id: "legacy".to_string(),
                server_dir: config.server_dir.clone(),
                server_jar: config.server_jar.clone(),
                mods_dir: config.mods_dir.clone(),
                installer_cache_dir: config.data_dir.join(".cache").join("installers"),
                minecraft_version: cfg.minecraft_version,
                loader_info: cfg.mod_loader.clone(),
                java_args: cfg.java_args,
                mc_port: cfg.mc_port,
                public_port: cfg.public_port,
            },
            console,
            None,
        )
    }

    /// Multi-instance wiring: the process manager is bound to one isolated
    /// instance.
    pub fn for_instance(
        config: Arc<InstanceConfig>,
        server_dir: PathBuf,
        installer_cache_dir: PathBuf,
        console: Arc<ConsoleStreamHandler>,
    ) -> Self {
        Self::for_instance_with_driver(config, server_dir, installer_cache_dir, console, None)
    }

    /// Multi-instance wiring with an explicit process driver (e.g. DockerDriver).
    pub fn for_instance_with_driver(
        config: Arc<InstanceConfig>,
        server_dir: PathBuf,
        installer_cache_dir: PathBuf,
        console: Arc<ConsoleStreamHandler>,
        driver: Option<Arc<dyn ProcessDriver>>,
    ) -> Self {
        let loader_info = config
            .mod_loader
            .clone()
            .unwrap_or_else(|| ModLoaderInfo::new("vanilla", "", None));
        let mods_dir = server_dir
            .parent()
            .map(|p| p.join("mods"))
            .unwrap_or_else(|| server_dir.join("mods"));
        Self::new_from_context(
            LaunchContext {
                instance_id: config.id.clone(),
                server_dir: server_dir.clone(),
                server_jar: server_dir.join("server.jar"),
                mods_dir,
                installer_cache_dir,
                minecraft_version: config.minecraft_version.clone(),
                loader_info,
                java_args: config.java_args.clone(),
                mc_port: config.internal_mc_port,
                public_port: config.external_mc_port,
            },
            console,
            driver,
        )
    }

    /// Attaches or updates the process driver on this manager.
    pub fn with_driver(mut self, driver: Option<Arc<dyn ProcessDriver>>) -> Self {
        self.driver = driver;
        self
    }

    fn new_from_context(
        context: LaunchContext,
        console: Arc<ConsoleStreamHandler>,
        driver: Option<Arc<dyn ProcessDriver>>,
    ) -> Self {
        let (kill_tx, _) = tokio::sync::watch::channel(false);
        let watchdog = Arc::new(Mutex::new(
            crate::process::watchdog::WatchdogCircuitBreaker::new(context.server_dir.clone()),
        ));
        Self {
            context,
            console,
            inner: Arc::new(Mutex::new(ProcessInner {
                running: false,
                pid: None,
                stop_requested: false,
                exit_code: -1,
                start_time: None,
                spawned_instant: None,
                crashed_needs_intervention: false,
                stdin: None,
            })),
            watchdog,
            kill_tx,
            driver,
        }
    }

    pub fn is_crashed_needs_intervention(&self) -> bool {
        self.inner.lock().unwrap().crashed_needs_intervention
    }

    pub fn clear_crash_state(&self) {
        self.inner.lock().unwrap().crashed_needs_intervention = false;
        self.watchdog.lock().unwrap().reset_window();
    }

    pub fn is_running(&self) -> bool {
        self.inner.lock().unwrap().running
    }

    pub fn process_id(&self) -> Option<u32> {
        let inner = self.inner.lock().unwrap();
        if inner.running {
            inner.pid
        } else {
            None
        }
    }

    pub fn exit_code(&self) -> i32 {
        self.inner.lock().unwrap().exit_code
    }

    pub fn stop_requested(&self) -> bool {
        self.inner.lock().unwrap().stop_requested
    }

    pub fn start_time(&self) -> Option<std::time::SystemTime> {
        self.inner.lock().unwrap().start_time
    }

    pub fn is_abnormal_termination(&self) -> bool {
        let guard = self.inner.lock().unwrap();
        !guard.running && (!guard.stop_requested || guard.exit_code != 0)
    }

    /// Starts the server. Returns immediately; the process is supervised in the
    /// background and its console output is streamed to the console handler.
    /// The server matching the configured mod loader is installed on demand.
    pub async fn start(&self) -> Result<(), ProcessError> {
        {
            let inner = self.inner.lock().unwrap();
            if inner.running {
                return Err(ProcessError::AlreadyRunning);
            }
        }

        // Install the server matching the configured mod loader before launch.
        installer::ensure_server_installed(
            &self.context.server_dir,
            &self.context.server_jar,
            &self.context.installer_cache_dir,
            &self.context.minecraft_version,
            &self.context.loader_info,
        )
        .await
        .map_err(|e| ProcessError::Install(e.to_string()))?;

        // Reconcile managed mods into server/mods directory before booting JVM.
        // Client-only mods are excluded to protect the dedicated server JVM.
        let target_mods_dir = self.context.server_dir.join("mods");
        let bom_path = self
            .context
            .mods_dir
            .parent()
            .map(|p| p.join("bom.json"))
            .unwrap_or_else(|| self.context.mods_dir.join("bom.json"));
        let client_only_mods = get_client_only_mods(&bom_path);
        let synced_count = sync_mods(&self.context.mods_dir, &target_mods_dir, &client_only_mods)?;
        tracing::info!(
            "Synced {} mod(s) (excluded {} client-only) from {:?} to {:?}",
            synced_count,
            client_only_mods.len(),
            self.context.mods_dir,
            target_mods_dir
        );

        // Pin the server to its internal port on loopback only.
        let props_file = self.context.server_dir.join("server.properties");
        let mut props = if props_file.is_file() {
            ServerProperties::load(&props_file)?
        } else {
            ServerProperties::default()
        };
        props.set("server-port", &self.context.mc_port.to_string());
        // Always accept seamless ClientboundTransferPacket handoffs from the Zircon Void limbo hub.
        props.set("accepts-transfers", "true");
        // Inside a Docker container, 0.0.0.0 is required so Docker's 127.0.0.1 host port-forward
        // can reach the container namespace. For native host processes, bind loopback (127.0.0.1)
        // by default when a public multiplexer port is configured, and never overwrite an explicit 127.0.0.1.
        if self.driver.is_some() {
            props.set("server-ip", "0.0.0.0");
        } else if !props.as_map().contains_key("server-ip") {
            let default_bind = if self.context.public_port > 0 { "127.0.0.1" } else { "0.0.0.0" };
            props.set("server-ip", default_bind);
        }
        // Automatically repair max-players if corrupted (e.g. set to 0 by world preview generation) or missing.
        let current_max_players = props.get("max-players", "20");
        if current_max_players == "0" || current_max_players.trim().is_empty() {
            tracing::info!("Repairing max-players from '{current_max_players}' to '20' in server.properties");
            props.set("max-players", "20");
        }
        // Automatically repair enable-status if corrupted (e.g. set to false by world preview generation) or missing.
        let current_status = props.get("enable-status", "true");
        if current_status == "false" || current_status.trim().is_empty() {
            tracing::info!("Repairing enable-status from '{current_status}' to 'true' in server.properties");
            props.set("enable-status", "true");
        }
        // Automatically repair difficulty if corrupted by world preview generation (peaceful despawns hostile mobs on spawn).
        let current_diff = props.get("difficulty", "normal");
        if current_diff == "peaceful" || current_diff.trim().is_empty() {
            tracing::info!("Repairing difficulty from '{current_diff}' to 'normal' in server.properties");
            props.set("difficulty", "normal");
        }
        // Automatically repair entity spawning flags if corrupted by world preview generation.
        let current_monsters = props.get("spawn-monsters", "true");
        if current_monsters == "false" || current_monsters.trim().is_empty() {
            tracing::info!("Repairing spawn-monsters from '{current_monsters}' to 'true' in server.properties");
            props.set("spawn-monsters", "true");
        }
        let current_animals = props.get("spawn-animals", "true");
        if current_animals == "false" || current_animals.trim().is_empty() {
            tracing::info!("Repairing spawn-animals from '{current_animals}' to 'true' in server.properties");
            props.set("spawn-animals", "true");
        }
        let current_npcs = props.get("spawn-npcs", "true");
        if current_npcs == "false" || current_npcs.trim().is_empty() {
            tracing::info!("Repairing spawn-npcs from '{current_npcs}' to 'true' in server.properties");
            props.set("spawn-npcs", "true");
        }
        let current_view = props.get("view-distance", "10");
        if current_view == "4" {
            props.set("view-distance", "10");
        }
        let current_sim = props.get("simulation-distance", "10");
        if current_sim == "3" {
            props.set("simulation-distance", "10");
        }
        props.save(&props_file)?;

        if let Some(driver) = &self.driver {
            let java_version = detect_java_version(&self.context.minecraft_version);
            let limits = ProcessLimits::from_java_args(&self.context.java_args);
            let opts = ProcessLaunchOptions {
                instance_id: self.context.instance_id.clone(),
                server_dir: self.context.server_dir.clone(),
                internal_port: self.context.mc_port as u16,
                memory_args: self.context.java_args.clone(),
                java_version,
                limits,
            };

            driver.start(opts).await.map_err(ProcessError::Io)?;

            {
                let mut inner = self.inner.lock().unwrap();
                inner.running = true;
                inner.stop_requested = false;
                inner.exit_code = 0;
                inner.start_time = Some(std::time::SystemTime::now());
                inner.stdin = None;
            }

            let public_port_text = if self.context.public_port > 0 {
                format!(" (public port {})", self.context.public_port)
            } else {
                String::new()
            };
            self.console.accept(format!(
                "[wrapper] Starting Minecraft server container on internal port {}{}",
                self.context.mc_port, public_port_text
            ));

            // Stream container logs into console
            let (tx, mut rx) = tokio::sync::mpsc::channel(128);
            let console_logs = self.console.clone();
            tokio::spawn(async move {
                while let Some(line) = rx.recv().await {
                    console_logs.accept(line);
                }
            });
            let _ = driver.stream_logs(&self.context.instance_id, tx).await;

            // Telemetry probe task for container
            let console_telemetry = self.console.clone();
            let inner_telemetry = self.inner.clone();
            let mc_port = self.context.mc_port;
            let mc_version = self.context.minecraft_version.clone();
            let loader_type = self.context.loader_info.r#type.to_lowercase();
            let driver_cmd = driver.clone();
            let inst_id_telemetry = self.context.instance_id.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(8)).await;
                while inner_telemetry.lock().map(|g| g.running).unwrap_or(false) {
                    if console_telemetry.tps_tracker().is_active_monitoring_requested() {
                        let start = std::time::Instant::now();
                        if let Ok(stream) = tokio::time::timeout(
                            std::time::Duration::from_millis(1500),
                            tokio::net::TcpStream::connect(("127.0.0.1", mc_port as u16)),
                        )
                        .await
                        {
                            if let Ok(mut s) = stream {
                                let elapsed_ms = start.elapsed().as_millis() as u64;
                                console_telemetry.tps_tracker().record_ping(elapsed_ms);
                                let _ = s.shutdown().await;
                            }
                        }

                        let is_legacy_forge = loader_type == "forge"
                            && !mc_version.starts_with("1.20.3")
                            && !mc_version.starts_with("1.20.4")
                            && !mc_version.starts_with("1.20.5")
                            && !mc_version.starts_with("1.20.6")
                            && !mc_version.starts_with("1.21")
                            && !mc_version.starts_with("1.22")
                            && !mc_version.starts_with("26.");

                        let cmd = if is_legacy_forge {
                            "forge tps"
                        } else {
                            "tick query"
                        };

                        let _ = driver_cmd.send_command(&inst_id_telemetry, cmd).await;
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                }
            });

            // Container exit monitor task
            let driver_monitor = driver.clone();
            let inst_id_monitor = self.context.instance_id.clone();
            let inner_monitor = self.inner.clone();
            let console_monitor = self.console.clone();
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    match driver_monitor.is_running(&inst_id_monitor).await {
                        Ok(false) => break,
                        Err(_) => break,
                        _ => {}
                    }
                    if !inner_monitor.lock().map(|g| g.running).unwrap_or(false) {
                        break;
                    }
                }
                let mut guard = inner_monitor.lock().unwrap();
                guard.running = false;
                let stop_requested = guard.stop_requested;
                drop(guard);
                console_monitor.player_tracker().reset();
                console_monitor.tps_tracker().reset();
                if stop_requested {
                    console_monitor.accept("[wrapper] Minecraft server stopped".to_string());
                } else {
                    console_monitor.accept("[wrapper] Minecraft server container exited".to_string());
                }
            });

            return Ok(());
        }

        let java_version = detect_java_version(&self.context.minecraft_version);
        let java_bin = installer::ensure_java_installed(java_version)
            .await
            .map_err(|e| ProcessError::Install(e.to_string()))?;
        let mut command = tokio::process::Command::new(&java_bin);
        // Untrusted mod code runs inside this JVM: scrub the environment so
        // host secrets (AWS_ACCESS_KEY_ID, GITHUB_TOKEN, ...) can never leak
        // into the server process. Keep only what the JVM needs to function.
        command.env_clear();
        command.envs(std::env::vars().filter(|(k, _)| {
            let upper = k.to_ascii_uppercase();
            matches!(
                upper.as_str(),
                "PATH" | "SYSTEMROOT" | "USERPROFILE" | "HOME" | "TMP" | "TEMP"
            )
        }));
        let mut launch_args: Vec<String> = crate::process::driver::sanitize_server_java_args(&self.context.java_args)
            .map_err(ProcessError::Io)?;
        // Security hardening: proactively neutralize the Java4Shell (CVE-2026-114938)
        // vulnerability on Java 17+ by disabling the AVX-512 Base64 accelerated intrinsic
        if java_version >= 17 && !launch_args.iter().any(|t| {
            t.eq_ignore_ascii_case("-XX:+UseBASE64Intrinsics")
                || t.eq_ignore_ascii_case("-XX:-UseBASE64Intrinsics")
        }) {
            launch_args.push("-XX:-UseBASE64Intrinsics".to_string());
        }
        let loader = ModLoaderType::from_id(&self.context.loader_info.r#type) /* z0 */
            .unwrap_or(ModLoaderType::Vanilla); // z0
        if loader.is_forge_like()  { // z0
            let args_file = installer::find_server_args_file( /* z0 */
                &self.context.server_dir, // z0
                &self.context.loader_info.version, // z0
            ) /* z0 */
            .ok_or_else(||  { // z0
                ProcessError::Install( /* z0 */
                    "Forge/NeoForge server args file not found after installation".to_string(), // z0
                )
            })?; // z0
            let rel = args_file /* z0 */
                .strip_prefix(&self.context.server_dir) /* z0 */
                .unwrap_or(&args_file) /* z0 */
                .to_string_lossy() /* z0 */
                .into_owned(); // z0
            launch_args.push(format!("@{rel}")); // z0
        } else if loader == ModLoaderType::Quilt /* z0 */
            && self /* z0 */
                .context /* z0 */
                .server_dir /* z0 */
                .join("quilt-server-launch.jar") /* z0 */
                .is_file() /* z0 */
         { // z0
            launch_args.push("-jar".to_string()); // z0
            launch_args.push( /* z0 */
                self.context /* z0 */
                    .server_dir
                    .join("quilt-server-launch.jar")
                    .to_string_lossy() /* z0 */
                    .into_owned(), // z0
            ); // z0
        } else {
            if !self.context.server_jar.is_file() {
                return Err(ProcessError::Io(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!(
                        "No server.jar found at {}. Drop the vanilla/fabric server JAR into {}",
                        self.context.server_jar.display(),
                        self.context.server_dir.display()
                    ),
                )));
            }
            launch_args.push("-jar".to_string());
            launch_args.push(self.context.server_jar.to_string_lossy().into_owned());
        }
        launch_args.push("nogui".to_string());
        launch_args.push("--port".to_string());
        launch_args.push(self.context.mc_port.to_string());
        command
            .args(&launch_args)
            .current_dir(&self.context.server_dir)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        tracing::info!(
            "Launching: {}",
            std::iter::once(
                command
                    .as_std()
                    .get_program()
                    .to_string_lossy()
                    .into_owned()
            )
            .chain(launch_args)
            .collect::<Vec<_>>()
            .join(" ")
        );

        let mut child = command.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ProcessError::Install(format!(
                    "Java executable '{java_bin}' was not found on this system. Minecraft {} requires Java {java_version}. Please install Java from https://adoptium.net/ or configure JAVA_HOME in settings.",
                    self.context.minecraft_version
                ))
            } else {
                ProcessError::Io(e)
            }
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| std::io::Error::other("failed to take child stdin"))?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let child_pid = child.id();
        let exit_code = child_pid.map(|_| -1).unwrap_or(-1);

        {
            let mut inner = self.inner.lock().unwrap();
            inner.running = true;
            inner.pid = child_pid;
            inner.stop_requested = false;
            inner.crashed_needs_intervention = false;
            inner.exit_code = exit_code;
            inner.start_time = Some(std::time::SystemTime::now());
            inner.spawned_instant = Some(std::time::Instant::now());
            inner.stdin = Some(Arc::new(tokio::sync::Mutex::new(stdin)));
        }

        let public_port_text = if self.context.public_port > 0 {
            format!(" (public port {})", self.context.public_port)
        } else {
            String::new()
        };
        self.console.accept(format!(
            "[wrapper] Starting Minecraft server on internal port {}{}",
            self.context.mc_port, public_port_text
        ));

        // Pump stdout/stderr lines into the console.
        let console = self.console.clone();
        if let Some(mut out) = stdout {
            tokio::spawn(async move {
                use tokio::io::AsyncBufReadExt;
                let mut lines = tokio::io::BufReader::new(&mut out).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    console.accept(line);
                }
            });
        }
        let console_err = self.console.clone();
        if let Some(mut err) = stderr {
            tokio::spawn(async move {
                use tokio::io::AsyncBufReadExt;
                let mut lines = tokio::io::BufReader::new(&mut err).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    console_err.accept(line);
                }
            });
        }

        // Telemetry probe task: periodically queries tick performance & status ping.
        let console_telemetry = self.console.clone();
        let inner_telemetry = self.inner.clone();
        let mc_port = self.context.mc_port;
        let mc_version = self.context.minecraft_version.clone();
        let loader_type = self.context.loader_info.r#type.to_lowercase();
        tokio::spawn(async move {
            // Initial delay while server starts up and initializes world
            tokio::time::sleep(std::time::Duration::from_secs(8)).await;
            while inner_telemetry.lock().map(|g| g.running).unwrap_or(false) {
                // Only perform probes if a dashboard client is actively monitoring stats
                if console_telemetry.tps_tracker().is_active_monitoring_requested() {
                    // Measure TCP handshake latency to internal loopback port
                    let start = std::time::Instant::now();
                    if let Ok(stream) = tokio::time::timeout(
                        std::time::Duration::from_millis(1500),
                        tokio::net::TcpStream::connect(("127.0.0.1", mc_port as u16)),
                    )
                    .await
                    {
                        if let Ok(mut s) = stream {
                            let elapsed_ms = start.elapsed().as_millis() as u64;
                            console_telemetry.tps_tracker().record_ping(elapsed_ms);
                            let _ = s.shutdown().await;
                        }
                    }

                    // Issue non-intrusive tick query command to stdin:
                    // NeoForge, Fabric, Quilt, Vanilla, and all modern 1.20.3+ servers use `tick query`.
                    // Only legacy Forge (1.12–1.20.2) uses `forge tps`.
                    let is_legacy_forge = loader_type == "forge"
                        && !mc_version.starts_with("1.20.3")
                        && !mc_version.starts_with("1.20.4")
                        && !mc_version.starts_with("1.20.5")
                        && !mc_version.starts_with("1.20.6")
                        && !mc_version.starts_with("1.21")
                        && !mc_version.starts_with("1.22")
                        && !mc_version.starts_with("26.");

                    let cmd = if is_legacy_forge {
                        "forge tps"
                    } else {
                        "tick query"
                    };

                    let stdin_opt = {
                        let guard = inner_telemetry.lock().unwrap();
                        if guard.running {
                            guard.stdin.clone()
                        } else {
                            None
                        }
                    };

                    if let Some(stdin_arc) = stdin_opt {
                        let mut stdin = stdin_arc.lock().await;
                        let write_res = stdin.write_all(format!("{cmd}\n").as_bytes()).await;
                        if write_res.is_ok() {
                            let _ = stdin.flush().await;
                        }
                    }
                }

                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        });

        // Monitor task: waits for exit; can be interrupted by stop() to force-kill.
        let inner = self.inner.clone();
        let console = self.console.clone();
        let watchdog = self.watchdog.clone();
        let instance_id = self.context.instance_id.clone();
        let mut kill_rx = self.kill_tx.subscribe();
        tokio::spawn(async move {
            let outcome = tokio::select! {
                res = child.wait() => res,
                _ = kill_rx.changed() => {
                    // Force-kill requested by stop(). The wait future is dropped
                    // when this branch wins, releasing the borrow on child.
                    let _ = child.kill().await;
                    child.wait().await
                }
            };
            let code = outcome.map(|s| s.code().unwrap_or(-1)).unwrap_or(-1);
            let mut guard = inner.lock().unwrap();
            guard.exit_code = code;
            guard.running = false;
            guard.pid = None;
            let stop_requested = guard.stop_requested;
            let runtime = guard
                .spawned_instant
                .take()
                .map(|t| t.elapsed())
                .unwrap_or_default();
            drop(guard);
            console.player_tracker().reset();
            console.tps_tracker().reset();
            if stop_requested {
                console.accept(format!(
                    "[wrapper] Minecraft server stopped (exit code {code})"
                ));
            } else {
                console.accept(format!(
                    "[wrapper] Minecraft server exited unexpectedly with code {code}"
                ));
                tracing::warn!("Minecraft server exited with code {code}");

                let action = watchdog.lock().unwrap().record_crash(runtime);
                match action {
                    crate::process::watchdog::WatchdogAction::RestartImmediate { delay } => {
                        console.accept(format!(
                            "[wrapper] Watchdog: Tier 1 cleanup complete; recommended restart backoff {}s",
                            delay.as_secs()
                        ));
                    }
                    crate::process::watchdog::WatchdogAction::TripCircuitBreaker { reason, crash_file } => {
                        inner.lock().unwrap().crashed_needs_intervention = true;
                        let payload = serde_json::json!({
                            "event": "server:crashed",
                            "instanceId": instance_id,
                            "reason": reason,
                            "crashFile": crash_file.map(|p| p.to_string_lossy().into_owned()),
                        });
                        console.accept(format!("[wrapper] server:crashed {payload}"));
                        tracing::error!("Watchdog circuit breaker tripped: {reason}");
                    }
                }
            }
        });

        Ok(())
    }

    /// Writes a command to the server's stdin (e.g. "say hello").
    pub async fn send_command(&self, command: &str) -> Result<(), ProcessError> {
        if command.contains(['\n', '\r', '\0']) {
            return Err(ProcessError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Server console command must not contain newline or NUL characters",
            )));
        }
        if let Some(driver) = &self.driver {
            return driver
                .send_command(&self.context.instance_id, command)
                .await
                .map_err(ProcessError::Io);
        }

        let stdin_arc = {
            let inner = self.inner.lock().unwrap();
            if !inner.running {
                return Err(ProcessError::NotRunning);
            }
            inner.stdin.clone().ok_or(ProcessError::NotRunning)?
        };
        let mut stdin = stdin_arc.lock().await;
        stdin.write_all(format!("{command}\n").as_bytes()).await?;
        stdin.flush().await?;
        tracing::debug!("Sent command: {command}");
        Ok(())
    }

    /// Sends `stop`, waits for a graceful exit, then force-kills if needed.
    pub async fn stop(&self) {
        if let Some(driver) = &self.driver {
            {
                let mut inner = self.inner.lock().unwrap();
                if !inner.running {
                    return;
                }
                inner.stop_requested = true;
            }
            self.console
                .accept("[wrapper] Stopping Minecraft server container...".to_string());
            let _ = driver.stop(&self.context.instance_id, 15).await;
            self.inner.lock().unwrap().running = false;
            self.console.player_tracker().reset();
            self.console.tps_tracker().reset();
            return;
        }

        {
            let mut inner = self.inner.lock().unwrap();
            if !inner.running {
                return;
            }
            inner.stop_requested = true;
        }
        self.console
            .accept("[wrapper] Stopping Minecraft server...".to_string());
        let _ = self.send_command("stop").await;

        // Wait up to 15s for a graceful exit, then force-kill.
        let mut waited = 0u32;
        while self.is_running() && waited < 150 {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            waited += 1;
        }
        if self.is_running() {
            tracing::warn!("Server did not stop gracefully, force killing");
            let _ = self.kill_tx.send(true);
            // Wait for the monitor to reap the child.
            let mut waited = 0u32;
            while self.is_running() && waited < 50 {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                waited += 1;
            }
        }
        self.inner.lock().unwrap().running = false;
    }
}

/// Reads the BOM file if present to discover which mods are marked as client-only.
fn get_client_only_mods(bom_path: &std::path::Path) -> std::collections::HashSet<String> {
    let mut client_only = std::collections::HashSet::new();
    if bom_path.is_file() {
        if let Ok(content) = std::fs::read_to_string(bom_path) {
            if let Ok(bom) = serde_json::from_str::<zircon_core::model::BillOfMaterials>(&content) {
                for m in bom.mods {
                    if m.side == zircon_core::model::ModSide::Client {
                        client_only.insert(m.filename);
                    }
                }
            }
        }
    }
    client_only
}

/// Reconciles target mods directory (`<server_dir>/mods`) with source mods directory (`<mods_dir>`).
/// Purges stale files in target and copies missing/modified files from source.
/// Client-only mods are skipped and purged from target to protect the dedicated server JVM.
fn sync_mods(
    source_mods_dir: &std::path::Path,
    target_mods_dir: &std::path::Path,
    client_only_mods: &std::collections::HashSet<String>,
) -> Result<usize, ProcessError> {
    std::fs::create_dir_all(target_mods_dir)?;

    let mut source_files = std::collections::HashSet::new();

    if source_mods_dir.is_dir() {
        let entries = std::fs::read_dir(source_mods_dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                tracing::warn!("Refusing to sync symlink in mods directory: {:?}", path);
                continue;
            }
            if file_type.is_file() {
                if let Some(filename_os) = path.file_name() {
                    let filename = filename_os.to_string_lossy().to_string();
                    if client_only_mods.contains(&filename) {
                        tracing::debug!("Skipping client-only mod {:?} for server runtime", filename);
                        continue;
                    }

                    source_files.insert(filename_os.to_os_string());
                    let target_path = target_mods_dir.join(filename_os);

                    if let Ok(tgt_meta) = std::fs::symlink_metadata(&target_path) {
                        if tgt_meta.file_type().is_symlink() {
                            std::fs::remove_file(&target_path)?;
                        }
                    }

                    let needs_copy = match (entry.metadata(), std::fs::symlink_metadata(&target_path)) {
                        (Ok(src_m), Ok(tgt_m)) if tgt_m.is_file() => {
                            src_m.len() != tgt_m.len()
                                || src_m.modified().ok() != tgt_m.modified().ok()
                        }
                        _ => true,
                    };

                    if needs_copy {
                        std::fs::copy(&path, &target_path)?;
                        tracing::info!("Synced mod file {:?} to server mods directory", filename);
                    }
                }
            }
        }
    }

    if target_mods_dir.is_dir() {
        let entries = std::fs::read_dir(target_mods_dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let ft = entry.file_type()?;
            if ft.is_file() || ft.is_symlink() {
                if let Some(filename) = path.file_name() {
                    if !source_files.contains(filename) || ft.is_symlink() {
                        tracing::info!("Purging stale/client-only server mod file {:?}", filename);
                        std::fs::remove_file(&path)?;
                    }
                }
            }
        }
    }

    Ok(source_files.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_mods_copies_and_purges_correctly() {
        let dir = crate::test_util::temp_dir("sync_mods");
        let src = dir.join("instance_mods");
        let tgt = dir.join("server_mods");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&tgt).unwrap();

        // 1. Create source mods
        std::fs::write(src.join("mod_a.jar"), b"mod_a_data_v1").unwrap();
        std::fs::write(src.join("mod_b.jar"), b"mod_b_data").unwrap();

        // Create stale mod in target
        std::fs::write(tgt.join("stale_mod.jar"), b"old").unwrap();

        // Sync with empty client_only
        let client_only = std::collections::HashSet::new();
        let count = sync_mods(&src, &tgt, &client_only).unwrap();
        assert_eq!(count, 2);
        assert!(tgt.join("mod_a.jar").is_file());
        assert!(tgt.join("mod_b.jar").is_file());
        assert!(!tgt.join("stale_mod.jar").exists());

        // 2. Update a mod file size
        std::fs::write(src.join("mod_a.jar"), b"mod_a_data_v2_longer").unwrap();
        sync_mods(&src, &tgt, &client_only).unwrap();
        assert_eq!(
            std::fs::read(tgt.join("mod_a.jar")).unwrap(),
            b"mod_a_data_v2_longer"
        );

        // 3. Exclude a mod via client_only filter
        let mut client_only_filter = std::collections::HashSet::new();
        client_only_filter.insert("mod_a.jar".to_string());
        let count_client = sync_mods(&src, &tgt, &client_only_filter).unwrap();
        assert_eq!(count_client, 1); // Only mod_b counted
        assert!(!tgt.join("mod_a.jar").exists()); // Purged from server runtime
        assert!(tgt.join("mod_b.jar").is_file());

        // 4. Remove a mod from source
        std::fs::remove_file(src.join("mod_b.jar")).unwrap();
        let count2 = sync_mods(&src, &tgt, &client_only).unwrap();
        assert_eq!(count2, 1); // Only mod_a remains in src
        assert!(!tgt.join("mod_b.jar").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn send_command_when_not_running_fails() {
        let console = Arc::new(ConsoleStreamHandler::new());
        let config = Arc::new(InstanceConfig::new("Test", "1.20.4", "vanilla", "", 25700));
        let pm = MinecraftProcessManager::for_instance(
            config,
            PathBuf::from("."),
            PathBuf::from("."),
            console,
        );
        assert!(!pm.is_running());
        assert!(matches!(
            pm.send_command("say hi").await,
            Err(ProcessError::NotRunning)
        ));
    }

    #[test]
    fn test_detect_java_version() {
        assert_eq!(detect_java_version("1.12.2"), 8);
        assert_eq!(detect_java_version("1.16.5"), 8);
        assert_eq!(detect_java_version("1.18.2"), 17);
        assert_eq!(detect_java_version("1.20.1"), 17);
        assert_eq!(detect_java_version("1.20.4"), 17);
        assert_eq!(detect_java_version("1.20.6"), 21);
        assert_eq!(detect_java_version("1.21.1"), 21);
        assert_eq!(detect_java_version("1.21.4"), 21);
        assert_eq!(detect_java_version("26.1"), 25);
        assert_eq!(detect_java_version("26.2"), 25);
        assert_eq!(detect_java_version("26.3"), 25);
        assert_eq!(detect_java_version("26.1-snapshot-1"), 25);
    }
}
