use super::*;
use macro_core::{
    bindings::{Binding, MacroStep},
    lighting::LightingSettings,
};
use std::{fs, path::PathBuf};
use uuid::Uuid;

fn profile() -> Profile {
    let mut bindings = vec![Binding::Unassigned; 25];
    bindings[0] = Binding::Hotkey {
        modifiers: 0,
        key: 115,
    };
    bindings[1] = Binding::Raw {
        bytes: [0x77, 1, 2, 3],
    };
    bindings[2] = Binding::Macro {
        steps: vec![
            MacroStep::Text {
                text: "Hello 界".into(),
            },
            MacroStep::Delay { ms: 20 },
            MacroStep::Hotkey {
                modifiers: 1,
                key: 4,
            },
        ],
    };
    Profile {
        format_version: 1,
        id: String::new(),
        name: "Work".into(),
        bindings,
        lighting: LightingSettings {
            mode: 1,
            speed: 2,
            hue: 85,
            saturation: 255,
            value: 100,
        },
    }
}

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("macro-transfer-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        assert!(
            self.0
                .canonicalize()
                .unwrap()
                .starts_with(std::env::temp_dir().canonicalize().unwrap())
        );
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn profile_roundtrip_preserves_all_controls_lighting_and_host_macros() {
    let root = Fixture::new();
    let path = root.0.join("Work.json");
    let profile = profile();
    write_profile(&path, &profile).unwrap();
    assert_eq!(read_profile(&path).unwrap(), profile);
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
}

#[test]
fn invalid_export_never_overwrites_the_existing_file() {
    let root = Fixture::new();
    let path = root.0.join("Work.json");
    let mut profile = profile();
    write_profile(&path, &profile).unwrap();
    let original = fs::read(&path).unwrap();
    profile.bindings.pop();
    assert!(write_profile(&path, &profile).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(write_profile(&root.0.join("Work.txt"), &profile).is_err());
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
}

#[test]
fn import_rejects_wrong_format_extension_and_oversized_files() {
    let root = Fixture::new();
    let path = root.0.join("Input.json");
    fs::write(&path, b"not json").unwrap();
    assert!(
        read_profile(&path)
            .unwrap_err()
            .to_string()
            .contains("Invalid profile JSON")
    );
    let mut invalid = profile();
    invalid.format_version = 2;
    fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert!(read_profile(&path).is_err());
    fs::write(&path, vec![b' '; MAX_PROFILE_BYTES as usize + 1]).unwrap();
    assert!(
        read_profile(&path)
            .unwrap_err()
            .to_string()
            .contains("1 MB")
    );
    assert!(read_profile(&root.0.join("Input.txt")).is_err());
    let mut valid = serde_json::to_vec(&profile()).unwrap();
    valid.resize(MAX_PROFILE_BYTES as usize, b' ');
    fs::write(&path, valid).unwrap();
    assert_eq!(read_profile(&path).unwrap(), profile());
}

#[test]
fn suggested_names_cannot_be_paths_or_windows_device_names() {
    for name in [
        "../Work",
        "C:\\Work:*?",
        "CON",
        "LPT1",
        "COM9.json",
        "...",
        "界 Work",
    ] {
        let name = export_name(name);
        assert!(name.ends_with(".json"));
        assert!(
            !name
                .chars()
                .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        );
        assert!(!name.starts_with('.'));
    }
    assert_eq!(export_name("Current board"), "Current board.json");
    assert_eq!(export_name("CON"), "Profile-CON.json");
    assert_eq!(export_name(" ... "), "Profile.json");
}
