use normalize_path::NormalizePath;

use crate::{
    logger::logger::Logger,
    repokit::{repokit_command::RepoKitCommand, repokit_runtime::RepoKitRuntime},
};

pub struct ExecutableMeta {}

impl ExecutableMeta {
    pub fn registered(definition: &RepoKitCommand, command: &str) {
        Logger::with_surrounding_space(|| {
            println!(
                "{}{} {} {}",
                Logger::indent(Some(0)),
                Logger::with_theme(|theme| theme.prefix("Running Service")),
                Logger::with_theme(|theme| theme.highlight(&definition.name.to_string())),
                Logger::with_theme(|theme| theme.description(&definition.description)),
            );
            let command_definition = definition.commands.get(command).unwrap();
            println!(
                "{}{} {} {}",
                Logger::indent(Some(0)),
                Logger::with_theme(|theme| theme.prefix("Executing Command")),
                Logger::with_theme(|theme| theme.highlight(command)),
                Logger::with_theme(|theme| theme.description(&command_definition.description)),
            );
            RepoKitRuntime::with_runtime(|runtime| {
                let service_location = &runtime
                    .typescript_library
                    .config_path
                    .clone()
                    .parent()
                    .unwrap()
                    .join(&definition.location)
                    .normalize();
                println!(
                    "{}{} {} {}",
                    Logger::indent(Some(0)),
                    Logger::with_theme(|theme| theme.prefix("Opening Shell")),
                    Logger::with_theme(|theme| theme.command(&command_definition.command)),
                    Logger::with_theme(|theme| theme
                        .description(&service_location.parent().unwrap().to_string_lossy())),
                );
                println!(
                    "{}{} {} {}",
                    Logger::indent(Some(0)),
                    Logger::with_theme(|theme| theme.prefix("Definition")),
                    Logger::with_theme(|theme| theme.highlight("file system:")),
                    Logger::with_theme(
                        |theme| theme.description(&service_location.to_string_lossy())
                    ),
                );
            });
        })
    }
}
