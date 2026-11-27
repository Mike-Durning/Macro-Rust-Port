use anyhow::{Context, ensure};
use serde::Deserialize;
use std::{
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        QueryFullProcessImageNameW, TerminateProcess,
    },
};

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WatcherRecord {
    id: u32,
    start_ticks: String,
}

pub fn stop() -> anyhow::Result<()> {
    let executable = std::env::current_exe()?;
    let root = executable
        .ancestors()
        .nth(3)
        .context("Missing workspace root")?;
    ensure!(
        executable == root.join("target/dev-server/macro-rust-port_leptos.exe"),
        "Unrecognized development service location"
    );
    let record_path = root.join("target/development-watch.json");
    let record: WatcherRecord = serde_json::from_slice(
        &std::fs::read(&record_path).context("Cannot read this project's watcher record")?,
    )?;
    let expected =
        PathBuf::from(std::env::var_os("USERPROFILE").context("Missing user directory")?)
            .join(".cargo/bin/cargo-leptos.exe");
    let handle = unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
            0,
            record.id,
        )
    };
    ensure!(
        !handle.is_null(),
        "Cannot open the recorded development watcher"
    );
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    let (actual, ticks) = identity(&handle)?;
    verify(&expected, &actual, &record.start_ticks, ticks)?;
    ensure!(
        unsafe { TerminateProcess(handle.as_raw_handle(), 0) } != 0,
        "Cannot stop the verified development watcher"
    );
    if let Err(error) = std::fs::remove_file(record_path) {
        tracing::warn!(%error, "Watcher stopped; could not remove its record");
    }
    tracing::info!("Stopped this project's development watcher");
    Ok(())
}

fn identity(handle: &OwnedHandle) -> anyhow::Result<(PathBuf, u64)> {
    let mut path = vec![0u16; 32768];
    let mut size = path.len() as u32;
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    ensure!(
        unsafe {
            QueryFullProcessImageNameW(handle.as_raw_handle(), 0, path.as_mut_ptr(), &mut size)
        } != 0
            && unsafe {
                GetProcessTimes(
                    handle.as_raw_handle(),
                    &mut creation,
                    &mut exit,
                    &mut kernel,
                    &mut user,
                )
            } != 0,
        "Cannot verify development watcher identity"
    );
    let path = std::ffi::OsString::from_wide(&path[..size as usize]);
    // Match Process.StartTime UTC ticks recorded by tools/launch.ps1 (.NET epoch).
    let ticks = ((creation.dwHighDateTime as u64) << 32 | creation.dwLowDateTime as u64)
        + 504_911_232_000_000_000;
    Ok((PathBuf::from(path), ticks))
}

fn verify(expected: &Path, actual: &Path, recorded: &str, ticks: u64) -> anyhow::Result<()> {
    ensure!(
        recorded.parse::<u64>()? == ticks,
        "Watcher start time changed; refusing to stop a reused PID"
    );
    ensure!(
        std::fs::canonicalize(expected)? == std::fs::canonicalize(actual)?,
        "Watcher executable differs; refusing to stop another application"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::verify;

    #[test]
    fn a_reused_pid_or_different_executable_is_rejected() {
        let executable = std::env::current_exe().unwrap();
        assert!(verify(&executable, &executable, "100", 101).is_err());
        let other = executable.parent().unwrap();
        assert!(verify(&executable, other, "100", 100).is_err());
        assert!(verify(&executable, &executable, "100", 100).is_ok());
    }
}
