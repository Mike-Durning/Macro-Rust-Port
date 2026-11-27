use macro_core::{
    model::ProfileSummary,
    profile_names::{MAX_NAME_LENGTH, available_name, validate_name, validate_unique_name},
};

fn summary(id: &str, name: &str) -> ProfileSummary {
    ProfileSummary {
        id: id.into(),
        name: name.into(),
    }
}

#[test]
fn rename_fields_share_the_profile_name_length_and_empty_rules() {
    assert!(validate_name("").is_err());
    assert!(validate_name(" \t ").is_err());
    assert!(validate_name(&"界".repeat(MAX_NAME_LENGTH)).is_ok());
    assert!(validate_name(&"界".repeat(MAX_NAME_LENGTH + 1)).is_err());
}

#[test]
fn names_ignore_case_and_surrounding_whitespace_but_allow_the_same_profile() {
    let profiles = vec![summary("saved", "Current board")];
    for name in ["Current board", "current BOARD", "  Current board\t"] {
        assert!(validate_unique_name("", name, &profiles).is_err());
        assert!(validate_unique_name("other", name, &profiles).is_err());
        assert!(validate_unique_name("saved", name, &profiles).is_ok());
    }
    assert!(validate_unique_name("", "Work", &profiles).is_ok());
    assert!(validate_unique_name("", "ä", &[summary("saved", "Ä")]).is_err());
}

#[test]
fn new_copies_skip_existing_numbered_names() {
    let profiles = vec![
        summary("a", "Current board"),
        summary("b", "CURRENT BOARD (2)"),
        summary("c", " Current board (3) "),
    ];
    assert_eq!(
        available_name("Current board", &profiles),
        "Current board (4)"
    );
    assert_eq!(available_name(" Work ", &profiles), "Work");
    assert_eq!(available_name("  ", &profiles), "New profile");
}

#[test]
fn numbered_copies_keep_unicode_names_within_the_profile_limit() {
    let name = "界".repeat(MAX_NAME_LENGTH);
    let profiles = vec![summary("saved", &name)];
    let copy = available_name(&name, &profiles);
    assert_eq!(copy.chars().count(), MAX_NAME_LENGTH);
    assert!(copy.ends_with(" (2)"));
    assert!(validate_unique_name("", &copy, &profiles).is_ok());
}
