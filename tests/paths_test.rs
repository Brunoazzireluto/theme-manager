use std::path::PathBuf;
use theme_manager::paths::{resolve_noctalia_palettes_dir, resolve_state_dir};

#[test]
fn state_dir_override_wins() {
    assert_eq!(resolve_state_dir(Some("/tmp/x/current")), PathBuf::from("/tmp/x/current"));
}

#[test]
fn state_dir_defaults_to_omarchy_layout() {
    assert!(resolve_state_dir(None).ends_with(".local/state/omarchy/current"));
    assert!(resolve_state_dir(Some("  ")).ends_with(".local/state/omarchy/current"));
}

#[test]
fn noctalia_palettes_dir_precedence() {
    assert_eq!(
        resolve_noctalia_palettes_dir(Some("/n"), Some("/x")),
        PathBuf::from("/n/palettes")
    );
    assert_eq!(
        resolve_noctalia_palettes_dir(None, Some("/x")),
        PathBuf::from("/x/noctalia/palettes")
    );
    assert!(resolve_noctalia_palettes_dir(None, None).ends_with(".config/noctalia/palettes"));
}
