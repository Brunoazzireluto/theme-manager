use std::env;
use theme_manager::app::{Tab, ThemeManagerApp};

fn print_help() {
    println!(
        r#"Theme Manager - Fast Overlay Theme & Wallpaper Picker

USAGE:
    theme-manager [OPTIONS]

OPTIONS:
    -t, --themes          Open Themes mode (default)
    -w, --wallpapers      Open Wallpapers mode
    -i, --install [URL]   Open Install mode (optionally prefill Git URL)
    -h, --help            Print help information

KEYBINDINGS:
    Esc                   Exit immediately
    Tab                   Cycle through modes (Themes -> Wallpapers -> Install)
    1, 2, 3               Switch modes directly
    Arrow keys            Navigate cards (Up, Down, Left, Right)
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
            .with_app_id("theme-manager")
            .with_title("Theme Manager"),
        ..Default::default()
    };

    eframe::run_native(
        "theme-manager",
        native_options,
        Box::new(move |_cc| {
            let mut app = ThemeManagerApp::new(initial_tab);
            if let Some(url) = prefill_url {
                app.install_state.git_url = url.clone();
                if let Some(name) = theme_manager::theme::installer::extract_theme_name(&url) {
                    app.install_state.custom_name = name;
                }
            }
            Ok(Box::new(app))
        }),
    )
}
