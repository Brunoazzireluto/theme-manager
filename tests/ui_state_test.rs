use omarchy_theme_manager::app::{AppState, Tab};

#[test]
fn test_app_search_filter() {
    let mut state = AppState::default();
    state.search_query = "nord".to_string();
    assert_eq!(state.filter_matches("tokyo-night"), false);
    assert_eq!(state.filter_matches("nord-frost"), true);
    assert_eq!(state.filter_matches("NORD"), true);
}

#[test]
fn test_app_tab_switch() {
    let mut state = AppState::default();
    assert_eq!(state.current_tab, Tab::Themes);
    state.switch_tab(Tab::Wallpapers);
    assert_eq!(state.current_tab, Tab::Wallpapers);
    state.switch_tab(Tab::Install);
    assert_eq!(state.current_tab, Tab::Install);
}
