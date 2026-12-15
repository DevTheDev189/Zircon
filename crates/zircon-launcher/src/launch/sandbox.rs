//! Cross-platform OS-level mod sandboxing (AppContainer on Windows, Seatbelt
//! `sandbox-exec` on macOS, Bubblewrap `bwrap` on Linux) for isolating
//! untrusted Minecraft JVM processes from personal files, browsers, and tokens.

use std::path::{Path, PathBuf};
use std::process::ExitStatus;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Stdio;
use std::sync::Arc;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Child;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use tokio::process::Command;

use crate::error::LauncherError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxStatus {
    pub supported: bool,
    pub backend: String,
    pub detail: String,
}

/// Cross-platform child process handle supporting both `tokio::process::Child`
/// (standard / Seatbelt / Bubblewrap) and Win32 AppContainer `CreateProcessW`.
pub enum GameChild {
    Tokio(Child),
    #[cfg(target_os = "windows")]
    Win32(windows_impl::AppContainerProcess),
}

impl GameChild {
    pub fn id(&self) -> Option<u32> {
        match self {
            GameChild::Tokio(c) => c.id(),
            #[cfg(target_os = "windows")]
            GameChild::Win32(p) => Some(p.pid),
        }
    }

    pub async fn wait(&mut self) -> std::io::Result<ExitStatus> {
        match self {
            GameChild::Tokio(c) => c.wait().await,
            #[cfg(target_os = "windows")]
            GameChild::Win32(p) => p.wait().await,
        }
    }

    pub fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        match self {
            GameChild::Tokio(c) => c.try_wait(),
            #[cfg(target_os = "windows")]
            GameChild::Win32(p) => p.try_wait(),
        }
    }

    pub async fn kill(&mut self) -> std::io::Result<()> {
        match self {
            GameChild::Tokio(c) => c.kill().await,
            #[cfg(target_os = "windows")]
            GameChild::Win32(p) => p.kill(),
        }
    }
}

/// Checks whether native OS sandboxing is available on this host.
pub fn check_sandbox_support() -> SandboxStatus {
    #[cfg(target_os = "windows")]
    {
        SandboxStatus {
            supported: true,
            backend: "Windows AppContainer".to_string(),
            detail: "Isolates Minecraft & mods inside a low-privilege AppContainer SID; blocks access to Documents, browsers, and user credentials.".to_string(),
        }
    }
    #[cfg(target_os = "macos")]
    {
        let ok = Path::new("/usr/bin/sandbox-exec").is_file();
        SandboxStatus {
            supported: ok,
            backend: "macOS Seatbelt (sandbox-exec)".to_string(),
            detail: if ok {
                "Isolates Minecraft & mods with a Seatbelt profile restricting filesystem writes to the active instance directory.".to_string()
            } else {
                "/usr/bin/sandbox-exec was not found on this macOS system.".to_string()
            },
        }
    }
    #[cfg(target_os = "linux")]
    {
        let ok = find_on_path("bwrap").is_some();
        SandboxStatus {
            supported: ok,
            backend: "Linux Bubblewrap (bwrap)".to_string(),
            detail: if ok {
                "Isolates Minecraft & mods in a mount/PID namespace so ~/.ssh, browser profiles, and personal files are hidden.".to_string()
            } else {
                "Install 'bubblewrap' (e.g. apt install bubblewrap) to enable OS-level mod sandboxing.".to_string()
            },
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        SandboxStatus {
            supported: false,
            backend: "Unsupported".to_string(),
            detail: "OS sandboxing is not supported on this platform.".to_string(),
        }
    }
}

#[cfg(target_os = "linux")]
fn find_on_path(bin: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Resolves the shared Zircon launcher root directory (containing `assets`, `libraries`, `versions`, `runtimes`)
/// so the sandbox can grant read-only access to shared game assets.
pub fn shared_launcher_root(game_dir: &Path) -> Option<PathBuf> {
    // Usually <root>/instances/<id> or <root>/offline/<id>
    let parent = game_dir.parent()?;
    if parent
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == "instances" || n == "offline")
    {
        return parent.parent().map(Path::to_path_buf);
    }
    Some(parent.to_path_buf())
}

/// Builds a macOS Seatbelt `.sb` profile restricting writes to `game_dir` and `$TMPDIR`
/// while permitting read-only access to system frameworks, Java, and shared launcher assets.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn build_seatbelt_profile(
    game_dir: &Path,
    java_dir: Option<&Path>,
    shared_root: Option<&Path>,
) -> String {
    let esc = |p: &Path| p.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    let mut lines = vec![
        "(version 1)".to_string(),
        "(deny default)".to_string(),
        "(allow process-exec* process-fork sysctl-read mach-lookup ipc-posix-shm* user-preference-read)".to_string(),
        "(allow network-outbound network-inbound network-bind)".to_string(),
        "(allow iokit-open)".to_string(),
        "(allow file-read* (subpath \"/System\") (subpath \"/Library\") (subpath \"/usr\") (subpath \"/bin\") (subpath \"/sbin\") (subpath \"/dev\") (subpath \"/private/var/db\") (subpath \"/etc\") (subpath \"/private/etc\"))".to_string(),
        "(allow file-read* file-write* (subpath \"/private/tmp\") (subpath \"/tmp\") (subpath \"/private/var/folders\"))".to_string(),
        format!("(allow file-read* file-write* (subpath \"{}\"))", esc(game_dir)),
    ];
    if let Some(j) = java_dir {
        lines.push(format!("(allow file-read* (subpath \"{}\"))", esc(j)));
    }
    if let Some(root) = shared_root {
        lines.push(format!("(allow file-read* (subpath \"{}\"))", esc(root)));
    }
    lines.join("\n")
}

/// Builds a Linux `bwrap` (Bubblewrap) argument vector wrapping `command`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn build_bwrap_args(
    command: &[String],
    game_dir: &Path,
    java_dir: Option<&Path>,
    shared_root: Option<&Path>,
) -> Vec<String> {
    let mut args = vec![
        "--die-with-parent".to_string(),
        "--unshare-pid".to_string(),
        "--ro-bind".into(), "/usr".into(), "/usr".into(),
        "--ro-bind-try".into(), "/lib".into(), "/lib".into(),
        "--ro-bind-try".into(), "/lib64".into(), "/lib64".into(),
        "--ro-bind-try".into(), "/bin".into(), "/bin".into(),
        "--ro-bind-try".into(), "/etc".into(), "/etc".into(),
        "--dev-bind".into(), "/dev".into(), "/dev".into(),
        "--proc".into(), "/proc".into(),
        "--tmpfs".into(), "/tmp".into(),
    ];
    if let Some(j) = java_dir {
        let js = j.to_string_lossy().into_owned();
        args.extend(["--ro-bind-try".into(), js.clone(), js]);
    }
    if let Some(root) = shared_root {
        let rs = root.to_string_lossy().into_owned();
        args.extend(["--ro-bind-try".into(), rs.clone(), rs]);
    }
    let gs = game_dir.to_string_lossy().into_owned();
    args.extend(["--bind".into(), gs.clone(), gs]);
    args.push("--".to_string());
    args.extend(command.iter().cloned());
    args
}

/// Spawns `command` inside the platform's native OS sandbox.
pub fn spawn_sandboxed_game(
    command: &[String],
    game_dir: &Path,
    output: Option<Arc<dyn Fn(String) + Send + Sync>>,
) -> Result<GameChild, LauncherError> {
    if command.is_empty() {
        return Err(LauncherError::InvalidInput("Empty launch command".into()));
    }

    let java_dir = Path::new(&command[0])
        .parent()
        .and_then(|bin| bin.parent())
        .map(Path::to_path_buf);
    let shared_root = shared_launcher_root(game_dir);

    #[cfg(target_os = "windows")]
    {
        return windows_impl::spawn_in_app_container(
            command,
            game_dir,
            java_dir.as_deref(),
            shared_root.as_deref(),
            output,
        );
    }

    #[cfg(target_os = "macos")]
    {
        let profile = build_seatbelt_profile(game_dir, java_dir.as_deref(), shared_root.as_deref());
        let profile_path = game_dir.join(".zircon-sandbox.sb");
        std::fs::write(&profile_path, profile)?;

        let mut cmd = Command::new("/usr/bin/sandbox-exec");
        cmd.arg("-f").arg(&profile_path).arg("--").args(command);
        return spawn_tokio_sandboxed(cmd, game_dir, output);
    }

    #[cfg(target_os = "linux")]
    {
        let bwrap = find_on_path("bwrap").ok_or_else(|| {
            LauncherError::InvalidInput(
                "Sandbox Mode is enabled, but 'bubblewrap' (bwrap) is not installed.".into(),
            )
        })?;
        let args = build_bwrap_args(command, game_dir, java_dir.as_deref(), shared_root.as_deref());
        let mut cmd = Command::new(bwrap);
        cmd.args(args);
        return spawn_tokio_sandboxed(cmd, game_dir, output);
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = (java_dir, shared_root, output);
        Err(LauncherError::InvalidInput(
            "OS sandboxing is not supported on this platform.".into(),
        ))
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn spawn_tokio_sandboxed(
    mut cmd: Command,
    game_dir: &Path,
    output: Option<Arc<dyn Fn(String) + Send + Sync>>,
) -> Result<GameChild, LauncherError> {
    cmd.env_clear();
    cmd.envs(std::env::vars().filter(|(k, _)| {
        let upper = k.to_ascii_uppercase();
        matches!(
            upper.as_str(),
            "PATH" | "DISPLAY" | "WAYLAND_DISPLAY" | "XDG_RUNTIME_DIR" | "HOME" | "TMP" | "TEMP" | "TMPDIR"
        )
    }));
    cmd.current_dir(game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(LauncherError::from)?;
    if let Some(stdout) = child.stdout.take() {
        let cb = output.clone();
        tokio::spawn(async move { pump_stream(stdout, cb).await; });
    }
    if let Some(stderr) = child.stderr.take() {
        let cb = output.clone();
        tokio::spawn(async move { pump_stream(stderr, cb).await; });
    }
    Ok(GameChild::Tokio(child))
}

#[allow(dead_code)]
async fn pump_stream<R>(reader: R, output: Option<Arc<dyn Fn(String) + Send + Sync>>)
where
    R: AsyncRead + Unpin,
{
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if let Some(cb) = &output {
            cb(line);
        }
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use std::os::windows::process::ExitStatusExt;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::{
        CloseHandle, DuplicateHandle, GetLastError, DUPLICATE_SAME_ACCESS, HANDLE, INVALID_HANDLE_VALUE,
        PSID, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::Isolation::{
        CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
    };
    use windows_sys::Win32::Security::{
        CreateWellKnownSid, FreeSid, WinCapabilityInternetClientSid,
        WinCapabilityPrivateNetworkClientServerSid, SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES,
        SID_AND_ATTRIBUTES,
    };
    use windows_sys::Win32::System::Pipes::CreatePipe;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, GetCurrentProcess, GetExitCodeProcess,
        InitializeProcThreadAttributeList, TerminateProcess, UpdateProcThreadAttribute,
        WaitForSingleObject, CREATE_NO_WINDOW, EXTENDED_STARTUPINFO_PRESENT, HIGH_PRIORITY_CLASS,
        LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    };

    const APP_CONTAINER_NAME: &str = "Zircon.MinecraftInstance";
    const PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES_KEY: usize = 0x00020009;

    pub struct AppContainerProcess {
        pub pid: u32,
        process_handle: isize,
    }

    impl Drop for AppContainerProcess {
        fn drop(&mut self) {
            if self.process_handle != 0 {
                unsafe { CloseHandle(self.process_handle as HANDLE) };
            }
        }
    }

    impl AppContainerProcess {
        pub async fn wait(&self) -> std::io::Result<ExitStatus> {
            let h = self.process_handle;
            let code = tokio::task::spawn_blocking(move || unsafe {
                WaitForSingleObject(h as HANDLE, u32::MAX);
                let mut exit_code: u32 = 1;
                GetExitCodeProcess(h as HANDLE, &mut exit_code);
                exit_code
            })
            .await
            .map_err(|e| std::io::Error::other(e.to_string()))?;
            Ok(ExitStatus::from_raw(code))
        }

        pub fn try_wait(&self) -> std::io::Result<Option<ExitStatus>> {
            let res = unsafe { WaitForSingleObject(self.process_handle as HANDLE, 0) };
            if res == WAIT_OBJECT_0 {
                let mut exit_code: u32 = 1;
                unsafe { GetExitCodeProcess(self.process_handle as HANDLE, &mut exit_code) };
                Ok(Some(ExitStatus::from_raw(exit_code)))
            } else {
                Ok(None)
            }
        }

        pub fn kill(&self) -> std::io::Result<()> {
            let ok = unsafe { TerminateProcess(self.process_handle as HANDLE, 1) };
            if ok == 0 {
                Err(std::io::Error::last_os_error())
            } else {
                Ok(())
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn quote_win_arg(arg: &str) -> String {
        if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
            return arg.to_string();
        }
        let mut out = String::from("\"");
        let mut backslashes = 0usize;
        for c in arg.chars() {
            if c == '\\' {
                backslashes += 1;
            } else if c == '"' {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            } else {
                out.push_str(&"\\".repeat(backslashes));
                backslashes = 0;
                out.push(c);
            }
        }
        out.push_str(&"\\".repeat(backslashes * 2));
        out.push('"');
        out
    }

    fn ensure_app_container_sid() -> Result<(PSID, String), LauncherError> {
        let name_w = to_wide(APP_CONTAINER_NAME);
        let disp_w = to_wide("Zircon Minecraft Instance Sandbox");
        let desc_w = to_wide("Isolates Minecraft and mods from host files");
        let mut sid: PSID = null_mut();

        let hr = unsafe {
            CreateAppContainerProfile(
                name_w.as_ptr(),
                disp_w.as_ptr(),
                desc_w.as_ptr(),
                null(),
                0,
                &mut sid,
            )
        };
        if hr < 0 {
            let hr2 = unsafe { DeriveAppContainerSidFromAppContainerName(name_w.as_ptr(), &mut sid) };
            if hr2 < 0 || sid.is_null() {
                return Err(LauncherError::InvalidInput(format!(
                    "Failed to initialize Windows AppContainer profile (hr={hr2:#x})"
                )));
            }
        }

        let mut str_ptr: *mut u16 = null_mut();
        let ok = unsafe { ConvertSidToStringSidW(sid, &mut str_ptr) };
        if ok == 0 || str_ptr.is_null() {
            unsafe { FreeSid(sid) };
            return Err(LauncherError::InvalidInput(
                "Failed to convert AppContainer SID to string".into(),
            ));
        }
        let mut len = 0usize;
        unsafe {
            while *str_ptr.add(len) != 0 {
                len += 1;
            }
        }
        let sid_string = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(str_ptr, len) });
        Ok((sid, sid_string))
    }

    fn grant_icacls(path: &Path, sid_str: &str, perms: &str) {
        if !path.exists() {
            return;
        }
        let mut cmd = std::process::Command::new("icacls");
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let _ = cmd
            .arg(path)
            .arg("/grant")
            .arg(format!("*{sid_str}:(OI)(CI){perms}"))
            .arg("/Q")
            .output();
    }

    fn well_known_sid(wk: i32) -> Option<Vec<u8>> {
        let mut size: u32 = 68;
        let mut buf = vec![0u8; size as usize];
        let ok = unsafe { CreateWellKnownSid(wk, null_mut(), buf.as_mut_ptr() as PSID, &mut size) };
        if ok == 0 {
            buf.resize(size as usize, 0);
            let ok2 = unsafe { CreateWellKnownSid(wk, null_mut(), buf.as_mut_ptr() as PSID, &mut size) };
            if ok2 == 0 {
                return None;
            }
        }
        Some(buf)
    }

    pub fn spawn_in_app_container(
        command: &[String],
        game_dir: &Path,
        java_dir: Option<&Path>,
        shared_root: Option<&Path>,
        output: Option<Arc<dyn Fn(String) + Send + Sync>>,
    ) -> Result<GameChild, LauncherError> {
        let (container_sid, sid_str) = ensure_app_container_sid()?;
        grant_icacls(game_dir, &sid_str, "F");
        if let Some(j) = java_dir {
            grant_icacls(j, &sid_str, "RX");
        }
        if let Some(root) = shared_root {
            grant_icacls(root, &sid_str, "RX");
        }

        let mut net_sid = well_known_sid(WinCapabilityInternetClientSid).ok_or_else(|| {
            unsafe { FreeSid(container_sid) };
            LauncherError::InvalidInput("Failed to allocate InternetClient capability SID".into())
        })?;
        let mut lan_sid = well_known_sid(WinCapabilityPrivateNetworkClientServerSid).ok_or_else(|| {
            unsafe { FreeSid(container_sid) };
            LauncherError::InvalidInput("Failed to allocate PrivateNetwork capability SID".into())
        })?;

        let mut caps = [
            SID_AND_ATTRIBUTES {
                Sid: net_sid.as_mut_ptr() as PSID,
                Attributes: 4, // SE_GROUP_ENABLED
            },
            SID_AND_ATTRIBUTES {
                Sid: lan_sid.as_mut_ptr() as PSID,
                Attributes: 4,
            },
        ];

        let mut sec_caps = SECURITY_CAPABILITIES {
            AppContainerSid: container_sid,
            Capabilities: caps.as_mut_ptr(),
            CapabilityCount: caps.len() as u32,
            Reserved: 0,
        };

        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: null_mut(),
            bInheritHandle: 1,
        };
        let mut out_read: HANDLE = INVALID_HANDLE_VALUE;
        let mut out_write: HANDLE = INVALID_HANDLE_VALUE;
        let mut err_read: HANDLE = INVALID_HANDLE_VALUE;
        let mut err_write: HANDLE = INVALID_HANDLE_VALUE;

        unsafe {
            if CreatePipe(&mut out_read, &mut out_write, &sa, 0) == 0
                || CreatePipe(&mut err_read, &mut err_write, &sa, 0) == 0
            {
                FreeSid(container_sid);
                return Err(LauncherError::Io(std::io::Error::last_os_error()));
            }
            // Non-inheritable read ends via DuplicateHandle + close originals
            let cur = GetCurrentProcess();
            let mut out_read_clean: HANDLE = INVALID_HANDLE_VALUE;
            let mut err_read_clean: HANDLE = INVALID_HANDLE_VALUE;
            DuplicateHandle(cur, out_read, cur, &mut out_read_clean, 0, 0, DUPLICATE_SAME_ACCESS);
            DuplicateHandle(cur, err_read, cur, &mut err_read_clean, 0, 0, DUPLICATE_SAME_ACCESS);
            CloseHandle(out_read);
            CloseHandle(err_read);
            out_read = out_read_clean;
            err_read = err_read_clean;
        }

        let mut attr_size: usize = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut attr_size) };
        let mut attr_buf = vec![0u8; attr_size];
        let attr_list = attr_buf.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        if unsafe { InitializeProcThreadAttributeList(attr_list, 1, 0, &mut attr_size) } == 0 {
            unsafe {
                CloseHandle(out_read);
                CloseHandle(out_write);
                CloseHandle(err_read);
                CloseHandle(err_write);
                FreeSid(container_sid);
            }
            return Err(LauncherError::Io(std::io::Error::last_os_error()));
        }

        if unsafe {
            UpdateProcThreadAttribute(
                attr_list,
                0,
                PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES_KEY,
                &mut sec_caps as *mut _ as *mut _,
                std::mem::size_of::<SECURITY_CAPABILITIES>(),
                null_mut(),
                null_mut(),
            )
        } == 0
        {
            unsafe {
                DeleteProcThreadAttributeList(attr_list);
                CloseHandle(out_read);
                CloseHandle(out_write);
                CloseHandle(err_read);
                CloseHandle(err_write);
                FreeSid(container_sid);
            }
            return Err(LauncherError::Io(std::io::Error::last_os_error()));
        }

        let mut si: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.StartupInfo.hStdOutput = out_write;
        si.StartupInfo.hStdError = err_write;
        si.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
        si.lpAttributeList = attr_list;

        let cmdline = command
            .iter()
            .map(|a| quote_win_arg(a))
            .collect::<Vec<_>>()
            .join(" ");
        let mut cmdline_w = to_wide(&cmdline);
        let dir_w = to_wide(&game_dir.to_string_lossy());
        let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

        let ok = unsafe {
            CreateProcessW(
                null(),
                cmdline_w.as_mut_ptr(),
                null(),
                null(),
                1,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | HIGH_PRIORITY_CLASS,
                null(),
                dir_w.as_ptr(),
                &mut si.StartupInfo,
                &mut pi,
            )
        };

        unsafe {
            DeleteProcThreadAttributeList(attr_list);
            CloseHandle(out_write);
            CloseHandle(err_write);
            FreeSid(container_sid);
        }

        if ok == 0 {
            let err = unsafe { GetLastError() };
            unsafe {
                CloseHandle(out_read);
                CloseHandle(err_read);
            }
            return Err(LauncherError::InvalidInput(format!(
                "AppContainer CreateProcessW failed (win32 error {err})"
            )));
        }

        unsafe { CloseHandle(pi.hThread) };

        let stdout_file = unsafe { tokio::fs::File::from_std(std::fs::File::from_raw_handle(out_read as _)) };
        let stderr_file = unsafe { tokio::fs::File::from_std(std::fs::File::from_raw_handle(err_read as _)) };

        let cb_out = output.clone();
        tokio::spawn(async move { pump_stream(stdout_file, cb_out).await; });
        let cb_err = output;
        tokio::spawn(async move { pump_stream(stderr_file, cb_err).await; });

        tracing::info!(
            "Launched Minecraft inside Windows AppContainer '{}' (PID {})",
            APP_CONTAINER_NAME,
            pi.dwProcessId
        );

        Ok(GameChild::Win32(AppContainerProcess {
            pid: pi.dwProcessId,
            process_handle: pi.hProcess as isize,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seatbelt_profile_restricts_writes_to_game_dir() {
        let game = PathBuf::from("/Users/test/.mcmanager/instances/smp");
        let java = PathBuf::from("/Users/test/.mcmanager/runtimes/jdk-21");
        let root = PathBuf::from("/Users/test/.mcmanager");
        let sb = build_seatbelt_profile(&game, Some(&java), Some(&root));
        assert!(sb.contains("(deny default)"));
        assert!(sb.contains("(allow file-read* file-write* (subpath \"/Users/test/.mcmanager/instances/smp\"))"));
        assert!(sb.contains("(allow file-read* (subpath \"/Users/test/.mcmanager\"))"));
    }

    #[test]
    fn bwrap_args_bind_only_game_dir_rw() {
        let cmd = vec!["/usr/bin/java".to_string(), "-version".to_string()];
        let game = PathBuf::from("/home/u/.mcmanager/instances/smp");
        let args = build_bwrap_args(&cmd, &game, None, Some(Path::new("/home/u/.mcmanager")));
        assert!(args.contains(&"--unshare-pid".to_string()));
        assert!(args.contains(&"--bind".to_string()));
        assert!(args.ends_with(&["--".to_string(), "/usr/bin/java".to_string(), "-version".to_string()]));
    }
}
