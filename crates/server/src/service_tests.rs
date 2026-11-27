use super::*;
use macro_core::{lighting::LightingSettings, model::DeviceInfo};
use uuid::Uuid;

fn test_service() -> Service {
    let root = std::env::temp_dir().join(format!("macro-service-names-{}", Uuid::new_v4()));
    let store = Store::new(root.clone()).unwrap();
    let profile = Profile {
        format_version: 1,
        id: String::new(),
        name: "Current board".into(),
        bindings: vec![Binding::Unassigned; 25],
        lighting: LightingSettings {
            mode: 1,
            speed: 2,
            hue: 0,
            saturation: 255,
            value: 100,
        },
    };
    let profile = store.save(profile).unwrap();
    let snapshot = Snapshot {
        device: DeviceInfo {
            product_id: macro_core::PRODUCT_ID,
            firmware: macro_core::FIRMWARE,
            profile_count: 6,
            current_profile: 0,
            layer_count: 1,
            current_layer: 1,
            serial: "test".into(),
        },
        entries: profile.entries(),
        lighting: [0; 11],
    };
    let installed = Installed {
        profile,
        snapshot: snapshot.clone(),
    };
    store.set_active(&installed).unwrap();
    // No device is opened: these tests must not depend on hardware access.
    Service {
        store,
        runtime: Runtime::new(),
        installed: Some(installed),
        board: None,
        snapshot: Some(snapshot.clone()),
        device_error: None,
        read_generation: 1,
        read_requested: false,
    }
}

fn cleanup(service: Service) {
    let root = service.store.root.clone();
    drop(service);
    assert!(
        root.canonicalize()
            .unwrap()
            .starts_with(std::env::temp_dir().canonicalize().unwrap())
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_apply_fails_before_device_access_without_invalidating_state() {
    let mut service = test_service();
    let snapshot = service.snapshot.clone().unwrap();
    let mut duplicate = service.installed.as_ref().unwrap().profile.clone();
    duplicate.id.clear();
    duplicate.name = " CURRENT BOARD ".into();
    duplicate.bindings[0] = Binding::Hotkey {
        modifiers: 0,
        key: 58,
    };
    let error = service
        .apply(ApplyRequest {
            profile: duplicate,
            expected: snapshot.clone(),
        })
        .unwrap_err();
    assert!(error.to_string().contains("already exists"));
    assert_eq!(service.snapshot, Some(snapshot));
    assert!(service.device_error.is_none());
    assert_eq!(service.store.list().unwrap().len(), 1);
    cleanup(service);
}

#[test]
fn inactive_profile_rename_and_delete_preserve_installed_state_and_board() {
    let mut service = test_service();
    let snapshot = service.snapshot.clone();
    let active_path = service.store.root.join("active.json");
    let active_bytes = std::fs::read(&active_path).unwrap();
    let mut other = service.installed.as_ref().unwrap().profile.clone();
    other.id.clear();
    other.name = "Work".into();
    other.bindings[0] = Binding::Hotkey {
        modifiers: 0,
        key: 59,
    };
    let mut other = service.store.save(other).unwrap();
    let renamed = service
        .rename_profile(RenameProfileRequest {
            id: other.id.clone(),
            name: "  Games  ".into(),
        })
        .unwrap();
    other.name = "Games".into();
    assert_eq!(renamed, other);
    assert_eq!(service.store.load(&other.id).unwrap(), other);
    service.delete(&other.id).unwrap();
    assert!(service.store.load(&other.id).is_err());
    assert_eq!(std::fs::read(&active_path).unwrap(), active_bytes);
    assert_eq!(service.snapshot, snapshot);
    assert!(service.board.is_none());
    assert!(service.device_error.is_none());
    cleanup(service);
}

#[test]
fn installed_rename_preserves_applied_bindings_and_rejects_invalid_names() {
    let mut service = test_service();
    let snapshot = service.snapshot.clone();
    let installed = service.installed.clone().unwrap();
    let mut saved = installed.profile.clone();
    saved.bindings[0] = Binding::Hotkey {
        modifiers: 0,
        key: 59,
    };
    service.store.save(saved.clone()).unwrap();
    let mut other = saved.clone();
    other.id.clear();
    other.name = "Work".into();
    service.store.save(other).unwrap();
    let active_path = service.store.root.join("active.json");
    let active_bytes = std::fs::read(&active_path).unwrap();
    for name in [" work ".to_string(), " ".into(), "x".repeat(81)] {
        assert!(
            service
                .rename_profile(RenameProfileRequest {
                    id: saved.id.clone(),
                    name
                })
                .is_err()
        );
        assert_eq!(service.store.load(&saved.id).unwrap(), saved);
        assert_eq!(std::fs::read(&active_path).unwrap(), active_bytes);
    }
    let renamed = service
        .rename_profile(RenameProfileRequest {
            id: saved.id.clone(),
            name: "Main".into(),
        })
        .unwrap();
    saved.name = "Main".into();
    assert_eq!(renamed, saved);
    let mut expected = installed.profile;
    expected.name = "Main".into();
    assert_eq!(service.installed.as_ref().unwrap().profile, expected);
    assert_eq!(service.store.active().unwrap().unwrap().profile, expected);
    assert_eq!(service.snapshot, snapshot);
    cleanup(service);
}

#[test]
fn deleting_the_last_installed_preset_keeps_running_settings_without_recreating_it() {
    let service = test_service();
    let installed = service.installed.clone().unwrap();
    let active_path = service.store.root.join("active.json");
    let active_bytes = std::fs::read(&active_path).unwrap();
    let runtime = serde_json::to_value(service.runtime.status()).unwrap();

    service.delete(&installed.profile.id).unwrap();

    assert!(service.state().unwrap().profiles.is_empty());
    assert!(service.store.load(&installed.profile.id).is_err());
    assert_eq!(service.applied_profile(), Some(installed.profile.clone()));
    assert_eq!(service.current_bindings(), installed.profile.bindings);
    assert_eq!(service.snapshot, Some(installed.snapshot));
    assert_eq!(std::fs::read(&active_path).unwrap(), active_bytes);
    assert_eq!(
        serde_json::to_value(service.runtime.status()).unwrap(),
        runtime
    );
    assert!(service.board.is_none());
    assert!(service.device_error.is_none());
    let reopened = Store::new(service.store.root.clone()).unwrap();
    assert!(reopened.list().unwrap().is_empty());
    assert!(reopened.active().unwrap().is_some());
    assert!(service.delete(&installed.profile.id).is_err());
    assert!(service.delete("../active").is_err());
    assert_eq!(std::fs::read(&active_path).unwrap(), active_bytes);
    cleanup(service);
}
