mod dialogs;
#[cfg(test)]
mod tests;

use anyhow::{Context, anyhow, ensure};
use macro_core::model::{Profile, ProfileExport};
use std::{fs::File, io::Read, path::Path};

const MAX_PROFILE_BYTES: u64 = 1024 * 1024;

pub fn export(profile: Profile) -> anyhow::Result<Option<ProfileExport>> {
    profile.validate().map_err(|e| anyhow!(e))?;
    let Some(path) = dialogs::choose(Some(export_name(&profile.name)))? else {
        return Ok(None);
    };
    write_profile(&path, &profile)?;
    Ok(Some(ProfileExport {
        path: path.to_string_lossy().into_owned(),
    }))
}

pub fn import() -> anyhow::Result<Option<Profile>> {
    dialogs::choose(None)?
        .map(|path| read_profile(&path))
        .transpose()
}

fn write_profile(path: &Path, profile: &Profile) -> anyhow::Result<()> {
    check_extension(path)?;
    profile.validate().map_err(|e| anyhow!(e))?;
    ensure!(
        serde_json::to_vec_pretty(profile)?.len() as u64 <= MAX_PROFILE_BYTES,
        "Profile files must be smaller than 1 MB."
    );
    crate::storage::atomic_json(path, profile)
        .with_context(|| format!("Could not export to {}", path.display()))
}

fn read_profile(path: &Path) -> anyhow::Result<Profile> {
    check_extension(path)?;
    let file = File::open(path).with_context(|| format!("Could not open {}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_PROFILE_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_PROFILE_BYTES,
        "Profile files must be smaller than 1 MB."
    );
    let profile: Profile = serde_json::from_slice(&bytes).context("Invalid profile JSON")?;
    profile.validate().map_err(|e| anyhow!(e))?;
    Ok(profile)
}

fn check_extension(path: &Path) -> anyhow::Result<()> {
    ensure!(
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json")),
        "Choose a .json profile file."
    );
    Ok(())
}

fn export_name(name: &str) -> String {
    let name: String = name
        .chars()
        .take(80)
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let stem = name.trim_matches([' ', '.']);
    let device = stem
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&device.as_str())
        || ["COM", "LPT"].iter().any(|prefix| {
            device
                .strip_prefix(prefix)
                .is_some_and(|n| ["1", "2", "3", "4", "5", "6", "7", "8", "9"].contains(&n))
        });
    let stem = if stem.is_empty() {
        "Profile".to_string()
    } else if reserved {
        format!("Profile-{stem}")
    } else {
        stem.to_string()
    };
    format!("{stem}.json")
}
