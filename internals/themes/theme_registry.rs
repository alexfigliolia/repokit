use std::{collections::HashMap, sync::LazyLock};

use crate::themes::{
    built_in_themes::{
        default::DEFAULT, money::MONEY, seeing_red::SEEING_RED, the_blues::THE_BLUES,
    },
    theme::Theme,
    theme_colors::RepoKitTheme,
};

pub static BUILT_IN_THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    vec![
        Theme {
            name: DEFAULT_THEME_NAME.to_owned(),
            colors: DEFAULT,
        },
        Theme {
            name: "seeing-red".to_owned(),
            colors: SEEING_RED,
        },
        Theme {
            name: "the-blues".to_owned(),
            colors: THE_BLUES,
        },
        Theme {
            name: "money".to_owned(),
            colors: MONEY,
        },
    ]
});

pub static BUILT_IN_THEMES_MAP: LazyLock<HashMap<String, Theme>> = LazyLock::new(|| {
    HashMap::from_iter(
        BUILT_IN_THEMES
            .iter()
            .map(|theme| (theme.name.to_owned(), theme.to_owned())),
    )
});

pub static DEFAULT_THEME_NAME: &str = "default";

pub struct ThemeRegistry {
    pub theme: String,
    pub default_theme: String,
    pub themes: HashMap<String, Theme>,
}

impl ThemeRegistry {
    pub fn new() -> ThemeRegistry {
        ThemeRegistry {
            themes: BUILT_IN_THEMES_MAP.clone(),
            theme: DEFAULT_THEME_NAME.to_string(),
            default_theme: DEFAULT_THEME_NAME.to_string(),
        }
    }

    pub fn set_theme(&mut self, theme: &str) -> bool {
        if self.themes.contains_key(theme) && self.theme != theme {
            self.theme = theme.to_string();
            return true;
        }
        false
    }

    pub fn current_theme(&self) -> &Theme {
        if self.themes.contains_key(&self.theme) {
            return self
                .themes
                .get(&self.theme)
                .expect("the current theme was not found");
        }
        self.themes
            .get(&self.default_theme)
            .expect("default theme should always exist")
    }

    pub fn register_user_theme(&mut self, theme: &RepoKitTheme) {
        self.themes
            .insert(theme.name.clone(), Theme::from_configuration(theme));
    }

    pub fn register_theme(&mut self, theme: Theme) {
        let name = theme.name.clone();
        self.themes.insert(name, theme);
    }

    pub fn has(&self, theme: &str) -> bool {
        self.themes.contains_key(theme)
    }
}
