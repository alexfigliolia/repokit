use colored::Colorize;
use core::panic;
use schemars::JsonSchema;
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use crate::{
    context::typescript_library_installation::TypeScriptLibraryInstallation,
    internal_filesystem::file_builder::FileBuilder,
    logger::logger::Logger,
    repokit::{
        command_definition::CommandDefinition, repokit_command::RepoKitCommand,
        repokit_template::RepoKitTemplate,
    },
    themes::{theme_colors::RepoKitTheme, theme_registry::BUILT_IN_THEMES_MAP},
    typescript_library::typescript_templates::TypeScriptTemplate,
};

#[derive(Debug, Deserialize, Clone, JsonSchema)]
pub struct RootCommand {
    pub name: String,
    pub command: String,
    pub description: String,
    pub args: Option<HashMap<String, String>>,
}

impl RootCommand {
    pub fn from(name: &str, command: &CommandDefinition) -> RootCommand {
        RootCommand {
            name: name.to_string(),
            args: command.args.clone(),
            command: command.command.to_string(),
            description: command.description.to_string(),
        }
    }
}

#[derive(Debug, Deserialize, Clone, JsonSchema)]
pub struct RepoKitConfig {
    pub project: String,
    #[serde(rename = "thirdParty")]
    pub third_party: Vec<RepoKitCommand>,
    pub templates: Vec<RepoKitTemplate>,
    pub commands: HashMap<String, CommandDefinition>,
    pub themes: Vec<RepoKitTheme>,
}

impl RepoKitConfig {
    pub fn validate(configuration: RepoKitConfig) -> RepoKitConfig {
        let mut memo = HashSet::new();
        for template in &configuration.templates {
            if !memo.insert(&template.name) {
                RepoKitConfig::exit_on_duplicate(&template.name, "template");
            }
        }
        memo.clear();
        memo.shrink_to_fit();
        for command in &configuration.third_party {
            if !memo.insert(&command.name) {
                RepoKitConfig::exit_on_duplicate(&command.name, "third-party command");
            }
        }
        memo.clear();
        memo.shrink_to_fit();
        for theme in &configuration.themes {
            if !memo.insert(&theme.name) {
                RepoKitConfig::exit_on_duplicate(&theme.name, "theme");
            }
            if BUILT_IN_THEMES_MAP.contains_key(&theme.name) {
                Logger::exit_with_error(&format!(
                    "Your configured theme {} conflicts with one of my internals. Please rename it.",
                    Logger::with_theme(
                        |theme_preference| theme_preference.error_prefix(&theme.name)
                    )
                ));
            }
        }
        configuration
    }

    pub fn on_parsing_error(config_path: &Path) {
        Logger::info("There was an error parsing your configuration");
        Logger::info("This can occur if your configuration throws an error during parsing");
        Logger::info("Here's a link to the path I attempted to parse");
        Logger::log_file_path(&config_path.to_string_lossy());
        panic!();
    }

    pub fn create(library: &TypeScriptLibraryInstallation) {
        if library.config_path.exists() {
            Logger::info(
                format!(
                    "I found a Repokit configuration but could not resolve the exported {} instance",
                    Logger::with_theme(|theme| theme.highlight("RepokitConfig"))
                )
                .as_str(),
            );
            Logger::exit_with_info(format!(
                "Please double check that your config file exports a {} instance and is free of any sideffects that can cause the runtime to crash",
                Logger::with_theme(|theme| theme.highlight("RepokitConfig"))
            ).as_str());
        }
        Logger::info("Welcome to Repokit! Let's get you setup");
        let mut source = library.resolve_template(TypeScriptTemplate::ConfigurationTemplate);
        let mut target = FileBuilder::create(&library.config_path, |_| Logger::file_create_error());
        FileBuilder::copy_to(&mut source, &mut target, |_| Logger::file_write_error());
        Logger::info(
            format!(
                "Please fill out this file with your desired settings. Then run {}",
                Logger::with_theme(|theme| theme.highlight("repokit onboard"))
            )
            .as_str(),
        );
        Logger::log_file_path(&library.config_path.to_string_lossy());
        panic!();
    }

    fn exit_on_duplicate(name: &str, value_type: &str) {
        Logger::exit_with_error(&Logger::with_theme(|theme| {
            format!(
                "I've encountered two {value_type}s with the name {}. Please rename one of them.",
                theme.error_prefix(name).bold()
            )
        }));
    }
}
