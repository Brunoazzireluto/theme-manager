use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use theme_manager::app::{Tab, ThemeManagerApp};
use theme_manager::theme::installer::validate_theme_name;
use theme_manager::theme::noctalia;
use theme_manager::theme::scanner::default_theme_search_paths;

fn print_help() {
    println!(
        r#"Theme Manager - Fast Overlay Theme & Wallpaper Picker

USAGE:
    theme-manager [OPTIONS]
    theme-manager export-noctalia <THEME> [--output DIR]

OPTIONS:
    -t, --themes          Open Themes mode (default)
    -w, --wallpapers      Open Wallpapers mode
    -i, --install [URL]   Open Install mode (optionally prefill Git URL)
    -h, --help            Print help information

COMMANDS:
    export-noctalia <THEME> [--output DIR]
                          Convert the theme's colors.toml into a Noctalia palette
                          (default DIR: ~/.config/noctalia/palettes) and print its path.
                          Apply it with: noctalia msg color-scheme-set custom <THEME>

ENVIRONMENT:
    THEME_MANAGER_BACKEND    Force the apply backend: omarchy | fedora | standalone
    THEME_MANAGER_STATE_DIR  Current-theme state dir (default ~/.local/state/omarchy/current)

KEYBINDINGS:
    Esc                   Exit immediately
    Tab                   Cycle through modes (Themes -> Wallpapers -> Install)
    1, 2, 3               Switch modes directly
    Arrow keys            Navigate cards (Up, Down, Left, Right)
    Enter                 Select and apply (closes overlay)
"#
    );
}

fn run_export_noctalia(args: &[String]) -> ExitCode {
    let mut theme: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                let Some(dir) = args.get(i + 1) else {
                    eprintln!("export-noctalia: --output needs a directory");
                    return ExitCode::from(2);
                };
                output = Some(PathBuf::from(dir));
                i += 1;
            }
            other if theme.is_none() && !other.starts_with('-') => theme = Some(other.to_string()),
            other => {
                eprintln!("export-noctalia: unexpected argument '{}'", other);
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let Some(theme) = theme else {
        eprintln!("usage: theme-manager export-noctalia <THEME> [--output DIR]");
        return ExitCode::from(2);
    };
    if !validate_theme_name(&theme) {
        eprintln!("export-noctalia: invalid theme name '{}'", theme);
        return ExitCode::from(2);
    }

    let Some(colors) = noctalia::find_theme_colors(&theme, &default_theme_search_paths()) else {
        eprintln!("export-noctalia: {}", noctalia::ExportError::ThemeNotFound(theme));
        return ExitCode::FAILURE;
    };
    let out_dir = output.unwrap_or_else(theme_manager::paths::noctalia_palettes_dir);

    match noctalia::export_palette(&colors, &theme, &out_dir) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("export-noctalia: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("export-noctalia") {
        return run_export_noctalia(&args[2..]);
    }
    match run_gui(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("theme-manager: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn run_gui(args: &[String]) -> eframe::Result<()> {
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
