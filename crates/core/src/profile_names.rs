use crate::{Result, model::ProfileSummary};

pub const MAX_NAME_LENGTH: usize = 80;

pub fn validate_name(name: &str) -> Result<()> {
    if name.trim().is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err("Profile names need 1-80 characters.".into());
    }
    Ok(())
}

fn name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

pub fn validate_unique_name(id: &str, name: &str, profiles: &[ProfileSummary]) -> Result<()> {
    let key = name_key(name);
    if let Some(existing) = profiles
        .iter()
        .find(|p| (id.is_empty() || p.id != id) && name_key(&p.name) == key)
    {
        return Err(format!(
            "A profile named \"{}\" already exists. Choose a different name.",
            existing.name.trim()
        ));
    }
    Ok(())
}

/// Choose a readable name for a new copy without taking an existing profile's name.
pub fn available_name(name: &str, profiles: &[ProfileSummary]) -> String {
    let base = if name.trim().is_empty() {
        "New profile"
    } else {
        name.trim()
    };
    let base: String = base.chars().take(MAX_NAME_LENGTH).collect();
    if validate_unique_name("", &base, profiles).is_ok() {
        return base;
    }
    for number in 2.. {
        let suffix = format!(" ({number})");
        let stem: String = base
            .chars()
            .take(MAX_NAME_LENGTH - suffix.chars().count())
            .collect();
        let candidate = format!("{}{suffix}", stem.trim_end());
        if validate_unique_name("", &candidate, profiles).is_ok() {
            return candidate;
        }
    }
    unreachable!()
}
