use super::{atomic_json, check_id, read_json};
use anyhow::{Context, anyhow};
use macro_core::{model::ProfileSummary, naga::profiles::MouseProfile, profile_names};
use std::{fs, path::PathBuf};
use uuid::Uuid;

pub struct MouseStore {
    root: PathBuf,
}

impl MouseStore {
    pub fn new(data: PathBuf) -> anyhow::Result<Self> {
        let root = data.join("naga-x").join("profiles");
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn list(&self) -> anyhow::Result<Vec<MouseProfile>> {
        let mut profiles = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let path = entry?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let profile: MouseProfile = read_json(&path)
                .with_context(|| format!("Reading mouse profile {}", path.display()))?;
            profile.validate().map_err(anyhow::Error::msg)?;
            check_id(&profile.id)?;
            profiles.push(profile);
        }
        profiles.sort_by_key(|p| p.name.to_lowercase());
        Ok(profiles)
    }

    pub fn validate_save(&self, profile: &MouseProfile) -> anyhow::Result<()> {
        profile.validate().map_err(anyhow::Error::msg)?;
        if !profile.id.is_empty() {
            check_id(&profile.id)?;
        }
        let summaries: Vec<_> = self
            .list()?
            .into_iter()
            .map(|p| ProfileSummary {
                id: p.id,
                name: p.name,
            })
            .collect();
        profile_names::validate_unique_name(&profile.id, &profile.name, &summaries)
            .map_err(anyhow::Error::msg)
    }

    pub fn save(&self, mut profile: MouseProfile) -> anyhow::Result<MouseProfile> {
        self.validate_save(&profile)?;
        if profile.id.is_empty() {
            profile.id = Uuid::new_v4().to_string();
        }
        profile.name = profile.name.trim().to_string();
        atomic_json(&self.root.join(format!("{}.json", profile.id)), &profile)?;
        Ok(profile)
    }

    pub fn rename(&self, id: &str, name: String) -> anyhow::Result<MouseProfile> {
        check_id(id)?;
        let mut profile: MouseProfile = read_json(&self.root.join(format!("{id}.json")))?;
        profile.name = name;
        self.save(profile)
    }

    pub fn delete(&self, id: &str) -> anyhow::Result<Vec<MouseProfile>> {
        check_id(id)?;
        fs::remove_file(self.root.join(format!("{id}.json")))
            .map_err(|e| anyhow!("Could not delete mouse profile: {e}"))?;
        self.list()
    }
}

#[cfg(test)]
#[path = "mouse_tests.rs"]
mod tests;
