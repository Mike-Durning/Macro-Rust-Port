use macro_core::{
    bindings::{Binding, MacroStep, trigger},
    catalog,
    lighting::LightingSettings,
    model::{DeviceInfo, Profile, Snapshot},
};

fn profile() -> Profile {
    Profile {
        format_version: 1,
        id: String::new(),
        name: "Test".into(),
        bindings: vec![Binding::Unassigned; 25],
        lighting: LightingSettings {
            mode: 1,
            speed: 2,
            hue: 85,
            saturation: 255,
            value: 128,
        },
    }
}

#[test]
fn all_function_keys_and_modifiers_roundtrip_on_every_control() {
    for n in 1..=24 {
        let key = if n <= 12 { 57 + n } else { 91 + n };
        for slot in 0..25 {
            for modifiers in 0..=255 {
                let binding = Binding::Hotkey { modifiers, key };
                binding.validate().unwrap();
                assert_eq!(Binding::from_entry(binding.entry(slot)), binding);
            }
        }
    }
}
#[test]
fn reserved_macro_triggers_are_unique_and_never_use_windows_or_f12() {
    let mut triggers = std::collections::HashSet::new();
    for slot in 0..25 {
        let (modifiers, key) = trigger(slot);
        assert!(triggers.insert((modifiers, key)));
        assert!((104..=115).contains(&key));
        assert_eq!(modifiers & 0x88, 0);
    }
}
#[test]
fn macros_reject_recursive_and_right_modifier_alias_triggers() {
    let mut p = profile();
    p.bindings[0] = Binding::Macro {
        steps: vec![MacroStep::Text { text: "Hi".into() }],
    };
    assert!(p.validate().is_ok());
    p.bindings[1] = Binding::Hotkey {
        modifiers: 0x50,
        key: 104,
    };
    assert!(p.validate().is_err());
    p.bindings[1] = Binding::Unassigned;
    p.bindings[0] = Binding::Macro {
        steps: vec![MacroStep::Hotkey {
            modifiers: 5,
            key: 104,
        }],
    };
    assert!(p.validate().is_err());
}
#[test]
fn macro_limits_and_invalid_keys_are_rejected() {
    let mut p = profile();
    for steps in [
        vec![],
        vec![MacroStep::Delay { ms: 60001 }],
        vec![MacroStep::Text {
            text: "x".repeat(4097),
        }],
        vec![MacroStep::Hotkey {
            modifiers: 0,
            key: 1,
        }],
        vec![MacroStep::Delay { ms: 1 }; 65],
    ] {
        p.bindings[0] = Binding::Macro { steps };
        assert!(p.validate().is_err());
    }
    p.bindings[0] = Binding::Macro {
        steps: vec![
            MacroStep::Hotkey {
                modifiers: 3,
                key: 115,
            },
            MacroStep::Delay { ms: 60000 },
            MacroStep::Text {
                text: "Hello 🦀".into(),
            },
        ],
    };
    assert!(p.validate().is_ok());
}
#[test]
fn unknown_entries_survive_snapshot_conversion_and_json() {
    let mut entries = vec![[0x13, 0, 0, 0]; 25];
    entries[24] = [0x60, 7, 0xBB, 0xFF];
    let snapshot = Snapshot {
        device: DeviceInfo {
            product_id: 0xDCFC,
            firmware: 101,
            profile_count: 6,
            current_profile: 0,
            layer_count: 1,
            current_layer: 1,
            serial: "test".into(),
        },
        entries: entries.clone(),
        lighting: [1, 0, 1, 4, 2, 0, 1, 255, 85, 255, 128],
    };
    let p = Profile::from_snapshot(&snapshot);
    assert_eq!(p.entries(), entries);
    let decoded: Profile = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(p, decoded);
}
#[test]
fn catalog_contains_all_24_function_keys_and_eight_modifiers() {
    for n in 1..=24 {
        assert!(
            catalog::keys()
                .iter()
                .any(|(_, name)| name == &format!("F{n}"))
        );
    }
    assert_eq!(catalog::MODIFIERS.len(), 8);
}
