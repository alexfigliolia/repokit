use colored::Color;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone, JsonSchema)]
pub struct ThemeColorsType<T> {
    #[serde(rename = "prefixColor")]
    pub prefix_color: T,
    #[serde(rename = "commandColor")]
    pub command_color: T,
    #[serde(rename = "subcommandColor")]
    pub subcommand_color: T,
    #[serde(rename = "argColor")]
    pub arg_color: T,
    #[serde(rename = "descriptionColor")]
    pub description_color: T,
    #[serde(rename = "errorPrefixColor")]
    pub error_prefix_color: T,
    #[serde(rename = "highlightColor")]
    pub highlight_color: T,
}

pub type ThemeColors = ThemeColorsType<Color>;
pub type ThemeInputColors = ThemeColorsType<Option<Color>>;
pub type RepoKitThemeColors = ThemeColorsType<Option<String>>;

pub struct ThemeInput {
    pub name: String,
    pub colors: ThemeInputColors,
}

#[derive(Debug, Deserialize, Clone, JsonSchema)]
pub struct RepoKitTheme {
    pub name: String,
    pub colors: RepoKitThemeColors,
}
