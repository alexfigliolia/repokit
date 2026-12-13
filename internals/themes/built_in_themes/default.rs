use colored::Color;

use crate::themes::theme_colors::ThemeColors;

pub const DEFAULT: ThemeColors = ThemeColors {
    prefix_color: Color::BrightCyan,
    command_color: Color::BrightBlue,
    subcommand_color: Color::BrightCyan,
    arg_color: Color::Green,
    description_color: Color::TrueColor {
        r: 128,
        g: 128,
        b: 128,
    },
    error_prefix_color: Color::Red,
    highlight_color: Color::BrightBlue,
};
