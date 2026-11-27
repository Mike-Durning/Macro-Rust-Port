#![windows_subsystem = "windows"]

use std::{os::windows::process::CommandExt, process::Command};

fn main() {
    let result = (|| -> std::io::Result<()> {
        let executable = std::env::current_exe()?;
        let root = executable.parent().expect("launcher directory");
        let status = Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(root.join("tools/desktop-launch.ps1"))
            .current_dir(root)
            .creation_flags(0x08000000)
            .status()?;
        if !status.success() {
            std::process::exit(1);
        }
        Ok(())
    })();
    if result.is_err() {
        // The script displays startup errors; this covers failure to launch PowerShell.
        std::process::exit(1);
    }
}
