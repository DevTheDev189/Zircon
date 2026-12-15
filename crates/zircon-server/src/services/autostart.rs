//! Windows OS Autostart management via the user-level Registry Run key.
//!
//! Stores `ZirconServer` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! pointing to the running `zircon-server.exe` executable.
//!
//! This enables automatic boot when the user logs in, requiring no Administrator privileges
//! and avoiding manual `shell:startup` workarounds.

use std::env;
use std::path::Path;
use std::process::Command;

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "ZirconServer";

/// Builds the Registry Run command string, pinning `--work-dir` so Windows login
/// startup (which defaults CWD to System32) still finds `server-data` and `.env`.
pub fn build_autostart_command(exe_path: &Path, work_dir: &Path) -> Result<String, String> {
    let exe_str = exe_path
        .to_str()
        .ok_or_else(|| "Invalid UTF-8 in executable path".to_string())?;
    let dir_str = work_dir
        .to_str()
        .ok_or_else(|| "Invalid UTF-8 in working directory path".to_string())?;
    Ok(format!("\"{exe_str}\" --work-dir \"{dir_str}\""))
}

fn resolve_work_dir(exe_path: &Path) -> std::path::PathBuf {
    if let Ok(cwd) = env::current_dir() {
        if cwd.join("server-data").exists() || cwd.join(".env").exists() {
            return cwd;
        }
    }
    exe_path
        .parent()
        .map(Path::to_path_buf)
        .or_else(|| env::current_dir().ok())
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// Returns `true` if Zircon Server is configured to run on user login.
pub fn is_autostart_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("reg")
            .args(["query", RUN_KEY, "/v", VALUE_NAME])
            .output();

        match output {
            Ok(out) => out.status.success(),
            Err(_) => false,
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Registers the current executable with Windows startup.
pub fn enable_autostart() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let current_exe = env::current_exe()
            .map_err(|e| format!("Failed to get current executable path: {e}"))?;
        let work_dir = resolve_work_dir(&current_exe);
        let command_str = build_autostart_command(&current_exe, &work_dir)?;

        let status = Command::new("reg")
            .args(["add", RUN_KEY, "/v", VALUE_NAME, "/t", "REG_SZ", "/d", &command_str, "/f"])
            .status()
            .map_err(|e| format!("Failed to execute reg.exe: {e}"))?;

        if status.success() {
            tracing::info!("Registered Windows startup entry for {command_str}");
            Ok(())
        } else {
            Err(format!("reg.exe exited with non-zero status: {status}"))
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("Windows startup registration is only supported on Windows".to_string())
    }
}

/// Removes the Windows startup entry.
pub fn disable_autostart() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let status = Command::new("reg")
            .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
            .status()
            .map_err(|e| format!("Failed to execute reg.exe: {e}"))?;

        if status.success() {
            tracing::info!("Removed Windows startup entry for ZirconServer");
            Ok(())
        } else {
            // If already deleted or not found, treat as Ok
            Ok(())
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn build_autostart_command_includes_quoted_exe_and_work_dir() {
        let exe = PathBuf::from(r"C:\Program Files\Zircon\zircon-server.exe");
        let dir = PathBuf::from(r"C:\Program Files\Zircon");
        let cmd = build_autostart_command(&exe, &dir).unwrap();
        assert_eq!(
            cmd,
            r#""C:\Program Files\Zircon\zircon-server.exe" --work-dir "C:\Program Files\Zircon""#
        );
    }
}
