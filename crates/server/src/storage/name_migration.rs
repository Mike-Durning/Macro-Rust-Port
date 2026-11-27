use super::Store;
use macro_core::profile_names::{available_name, validate_unique_name};

/// Repair legacy duplicates on disk only; the installed profile keeps its name.
pub(super) fn repair_duplicates(store: &Store) -> anyhow::Result<()> {
    let mut profiles = store.list()?;
    let active = store.active()?.map(|installed| installed.profile.id);
    profiles.sort_by_key(|p| (active.as_ref() != Some(&p.id), p.id.clone()));
    let mut visited = Vec::new();
    for index in 0..profiles.len() {
        let summary = &profiles[index];
        if validate_unique_name(&summary.id, &summary.name, &visited).is_err() {
            let mut profile = store.load(&summary.id)?;
            // Reserve all names, including suffixes that have not been visited yet.
            profile.name = available_name(&profile.name, &profiles);
            profiles[index].name = store.save(profile)?.name;
        }
        visited.push(profiles[index].clone());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{Installed, atomic_json};
    use macro_core::{
        bindings::Binding,
        lighting::LightingSettings,
        model::{DeviceInfo, Profile, Snapshot},
    };
    use uuid::Uuid;

    #[test]
    fn legacy_duplicates_keep_installed_data_and_existing_suffixes() {
        let root = std::env::temp_dir().join(format!("macro-name-migration-{}", Uuid::new_v4()));
        let store = Store::new(root.clone()).unwrap();
        let mut originals = Vec::new();
        for (index, name) in ["Current board", " current BOARD ", "Current board (2)"]
            .into_iter()
            .enumerate()
        {
            let profile = Profile {
                format_version: 1,
                id: Uuid::new_v4().to_string(),
                name: name.into(),
                bindings: vec![
                    Binding::Hotkey {
                        modifiers: 0,
                        key: 58 + index as u8
                    };
                    25
                ],
                lighting: LightingSettings {
                    mode: 1,
                    speed: 2,
                    hue: 85,
                    saturation: 255,
                    value: 100,
                },
            };
            atomic_json(
                &root.join("profiles").join(format!("{}.json", profile.id)),
                &profile,
            )
            .unwrap();
            originals.push(profile);
        }
        let installed = Installed {
            profile: originals[0].clone(),
            snapshot: Snapshot {
                device: DeviceInfo {
                    product_id: macro_core::PRODUCT_ID,
                    firmware: macro_core::FIRMWARE,
                    profile_count: 6,
                    current_profile: 0,
                    layer_count: 1,
                    current_layer: 1,
                    serial: "test".into(),
                },
                entries: originals[0].entries(),
                lighting: [0; 11],
            },
        };
        store.set_active(&installed).unwrap();
        let active_bytes = std::fs::read(root.join("active.json")).unwrap();
        let reopened = Store::new(root.clone()).unwrap();
        let migrated = reopened.list().unwrap();
        assert_eq!(migrated.len(), originals.len());
        for (index, original) in originals.iter().enumerate() {
            let mut expected = original.clone();
            if index == 1 {
                expected.name = "current BOARD (3)".into();
            }
            assert_eq!(reopened.load(&original.id).unwrap(), expected);
            validate_unique_name(&expected.id, &expected.name, &migrated).unwrap();
        }
        assert_eq!(
            std::fs::read(root.join("active.json")).unwrap(),
            active_bytes
        );
        let stable: Vec<_> = originals
            .iter()
            .map(|p| std::fs::read(root.join("profiles").join(format!("{}.json", p.id))).unwrap())
            .collect();
        Store::new(root.clone()).unwrap();
        for (profile, bytes) in originals.iter().zip(stable) {
            assert_eq!(
                std::fs::read(root.join("profiles").join(format!("{}.json", profile.id))).unwrap(),
                bytes
            );
        }
        assert!(
            root.canonicalize()
                .unwrap()
                .starts_with(std::env::temp_dir().canonicalize().unwrap())
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
