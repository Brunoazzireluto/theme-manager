use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeColors {
    pub background: (u8, u8, u8),
    pub foreground: (u8, u8, u8),
    pub primary: (u8, u8, u8),
    pub secondary: (u8, u8, u8),
    pub accents: Vec<(u8, u8, u8)>,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            background: (24, 24, 37),
            foreground: (205, 214, 244),
            primary: (137, 180, 250),
            secondary: (245, 194, 231),
            accents: vec![
                (243, 139, 168),
                (166, 227, 161),
                (249, 226, 175),
                (137, 180, 250),
                (203, 166, 247),
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub path: PathBuf,
    pub preview_path: Option<PathBuf>,
    pub colors: ThemeColors,
    pub is_current: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wallpaper {
    pub path: PathBuf,
    pub filename: String,
    pub theme_name: String,
    pub is_current: bool,
}
