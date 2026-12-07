use std::env;
use omarchy_theme_manager::app::{Tab, ThemeManagerApp};

fn print_help() {
    println!(
        r#"Omarchy Theme Manager - Fast Overlay Theme & Wallpaper Picker

USAGE:
    omarchy-theme-manager [OPTIONS]

OPTIONS:
    -t, --themes          Open Themes tab (default)
    -w, --wallpapers      Open Wallpapers tab
    -i, --install [URL]   Open Install tab (optionally prefill Git URL)
    -h, --help            Print help information

KEYBINDINGS:
    Esc                   Exit immediately
    1, 2, 3               Switch tabs (Themes, Wallpapers, Install)
    Arrow keys            Navigate cards
    Enter                 Select and apply (closes overlay)
"#
    );
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut initial_tab = Tab::Themes;
    let mut prefill_url: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-t" | "--themes" => {
                initial_tab = Tab::Themes;
            }
            "-w" | "--wallpapers" => {
                initial_tab = Tab::Wallpapers;
            }
            "-i" | "--install" => {
                initial_tab = Tab::Install;
                if i + 1 < args.len() && !args[i + 1].starts_with('-') {
                    prefill_url = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_app_id("omarchy-theme-manager")
            .with_title("Omarchy Theme Manager"),
        ..Default::default()
    };

    eframe::run_native(
        "omarchy-theme-manager",
        native_options,
        Box::new(move |_cc| {
            let mut app = ThemeManagerApp::new(initial_tab);
            if let Some(url) = prefill_url {
                app.install_state.git_url = url.clone();
                if let Some(name) = omarchy_theme_manager::theme::installer::extract_theme_name(&url) {
                    app.install_state.custom_name = name;
                }
            }
            Ok(Box::new(app))
        }),
    )
}
