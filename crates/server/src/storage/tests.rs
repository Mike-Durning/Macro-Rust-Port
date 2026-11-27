use super::*;
use macro_core::{bindings::Binding, lighting::LightingSettings, model::Profile};
use uuid::Uuid;

fn profile(name: &str) -> Profile {
    Profile {
        format_version: 1,
        id: String::new(),
        name: name.into(),
        bindings: vec![Binding::Unassigned; 25],
        lighting: LightingSettings {
            mode: 1,
            speed: 2,
            hue: 85,
            saturation: 255,
            value: 100,
        },
    }
}

#[test]
fn profiles_save_update_reopen_and_reject_path_traversal() {
    let root = std::env::temp_dir().join(format!("macro-port-test-{}", Uuid::new_v4()));
    let store = Store::new(root.clone()).unwrap();
    assert!(!root.join("backups").exists());
    let profile = profile("Work");
    let first = store.save(profile.clone()).unwrap();
    let mut updated = first.clone();
    updated.name = "Work updated".into();
    store.save(updated.clone()).unwrap();
    assert_eq!(store.load(&first.id).unwrap(), updated);
    let second = store.save(profile).unwrap();
    assert_ne!(first.id, second.id);
    assert_eq!(store.list().unwrap().len(), 2);
    assert!(store.load("../active").is_err());
    assert!(store.delete("../../escape").is_err());
    let reopened = Store::new(root.clone()).unwrap();
    assert_eq!(reopened.load(&second.id).unwrap(), second);
    reopened.delete(&second.id).unwrap();
    assert_eq!(reopened.list().unwrap().len(), 1);
    assert!(
        root.canonicalize()
            .unwrap()
            .starts_with(std::env::temp_dir().canonicalize().unwrap())
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_creates_and_renames_leave_saved_profiles_unchanged() {
    let root = std::env::temp_dir().join(format!("macro-names-test-{}", Uuid::new_v4()));
    let store = Store::new(root.clone()).unwrap();
    let first = store.save(profile("Current board")).unwrap();
    let second = store.save(profile("Work")).unwrap();
    for name in ["Current board", "CURRENT BOARD", "  current board "] {
        let mut duplicate = profile(name);
        assert!(store.save(duplicate.clone()).is_err());
        duplicate.id = second.id.clone();
        assert!(store.save(duplicate).is_err());
    }
    assert_eq!(store.list().unwrap().len(), 2);
    assert_eq!(store.load(&first.id).unwrap(), first);
    assert_eq!(store.load(&second.id).unwrap(), second);
    assert_eq!(store.save(first.clone()).unwrap(), first);
    assert!(
        root.canonicalize()
            .unwrap()
            .starts_with(std::env::temp_dir().canonicalize().unwrap())
    );
    std::fs::remove_dir_all(root).unwrap();
}
