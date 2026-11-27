use anyhow::{Context, anyhow, ensure};
use macro_core::model::{Profile, ProfileSummary, Snapshot};
use std::{
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub mod mouse;
mod name_migration;
#[cfg(test)]
mod tests;

pub struct Store {
    pub root: PathBuf,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Installed {
    pub profile: Profile,
    pub snapshot: Snapshot,
}
impl Store {
    pub fn new(root: PathBuf) -> anyhow::Result<Self> {
        fs::create_dir_all(root.join("profiles"))?;
        let store = Self { root };
        name_migration::repair_duplicates(&store)?;
        Ok(store)
    }
    pub fn list(&self) -> anyhow::Result<Vec<ProfileSummary>> {
        let mut profiles = Vec::new();
        for entry in fs::read_dir(self.root.join("profiles"))? {
            let path = entry?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let profile: Profile =
                read_json(&path).with_context(|| format!("Reading profile {}", path.display()))?;
            profile.validate().map_err(|e| anyhow!(e))?;
            profiles.push(ProfileSummary {
                id: profile.id,
                name: profile.name,
            });
        }
        profiles.sort_by_key(|p| p.name.to_lowercase());
        Ok(profiles)
    }
    pub fn load(&self, id: &str) -> anyhow::Result<Profile> {
        check_id(id)?;
        read_json(&self.root.join("profiles").join(format!("{id}.json")))
    }
    /// Preflight runs under the service lock, before any USB or runtime mutation.
    pub fn validate_save(&self, profile: &Profile) -> anyhow::Result<()> {
        profile.validate().map_err(|e| anyhow!(e))?;
        if !profile.id.is_empty() {
            check_id(&profile.id)?;
        }
        macro_core::profile_names::validate_unique_name(&profile.id, &profile.name, &self.list()?)
            .map_err(|e| anyhow!(e))
    }
    pub fn save(&self, mut profile: Profile) -> anyhow::Result<Profile> {
        self.validate_save(&profile)?;
        if profile.id.is_empty() {
            profile.id = Uuid::new_v4().to_string();
        }
        check_id(&profile.id)?;
        profile.name = profile.name.trim().to_string();
        atomic_json(
            &self
                .root
                .join("profiles")
                .join(format!("{}.json", profile.id)),
            &profile,
        )?;
        Ok(profile)
    }
    pub fn delete(&self, id: &str) -> anyhow::Result<()> {
        check_id(id)?;
        fs::remove_file(self.root.join("profiles").join(format!("{id}.json")))?;
        Ok(())
    }
    pub fn active(&self) -> anyhow::Result<Option<Installed>> {
        let path = self.root.join("active.json");
        if !path.exists() {
            return Ok(None);
        }
        read_json(&path)
    }
    pub fn set_active(&self, installed: &Installed) -> anyhow::Result<()> {
        atomic_json(&self.root.join("active.json"), &Some(installed))
    }
}

fn check_id(id: &str) -> anyhow::Result<()> {
    ensure!(Uuid::parse_str(id).is_ok(), "Invalid profile ID");
    Ok(())
}
fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> anyhow::Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
pub fn atomic_json(path: &Path, value: &impl serde::Serialize) -> anyhow::Result<()> {
    use std::io::Write;
    let temporary = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(value)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
