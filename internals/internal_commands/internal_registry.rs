use std::collections::{HashMap, HashSet};

use crate::{
    executables::{
        internal_executable::InternalExecutable,
        internal_executable_definition::InternalExecutableDefinition,
    },
    internal_commands::{
        interactive::Interactive, list_commands::ListCommands, list_owners::ListOwners,
        list_themes::ListThemes, list_version::ListVersion, locate_command::LocateCommand,
        onboarder::Onboarder, register_command::RegisterCommand, search_commands::SearchCommands,
        upgrade_repokit::UpgradeRepoKit,
    },
    logger::logger::Logger,
};

pub struct InternalCommandRegistry;

impl InternalCommandRegistry {
    pub fn new() -> InternalCommandRegistry {
        InternalCommandRegistry {}
    }

    pub fn get_all(&self) -> InternalRegistry {
        let internals: [Box<dyn InternalExecutable>; 10] = [
            Box::new(Onboarder::new()),
            Box::new(Interactive::new()),
            Box::new(ListCommands::new()),
            Box::new(SearchCommands::new()),
            Box::new(ListOwners::new()),
            Box::new(LocateCommand::new()),
            Box::new(RegisterCommand::new()),
            Box::new(UpgradeRepoKit::new()),
            Box::new(ListThemes::new()),
            Box::new(ListVersion::new()),
        ];
        InternalRegistry::new(internals)
    }
}

pub struct InternalRegistry {
    pub command_names: HashSet<String>,
    pub map: HashMap<String, Box<dyn InternalExecutable>>,
}

impl InternalRegistry {
    pub fn new(internals: [Box<dyn InternalExecutable>; 10]) -> Self {
        let mut command_names = HashSet::new();
        let mut map: HashMap<String, Box<dyn InternalExecutable>> = HashMap::new();
        for command in internals {
            let InternalExecutableDefinition { name, short, .. } = command.get_definition();
            if map.contains_key(name) || map.contains_key(short) {
                Logger::error(&format!(
                    r#"A command with the name {} ({} for short) was registered more than once"#,
                    Logger::with_theme(|theme| theme.error_prefix(name)),
                    Logger::with_theme(|theme| theme.error_prefix(&format!(r#""{short}""#))),
                ));
                Logger::exit_with_error(
                    "Internal commands must have unique name and short aliases",
                );
            }
            command_names.insert(name.to_owned());
            map.insert(name.to_owned(), command.clone());
            map.insert(short.to_owned(), command);
        }
        Self { map, command_names }
    }

    pub fn get_command(&self, key: &str) -> Option<&Box<dyn InternalExecutable>> {
        self.map.get(key)
    }

    pub fn is_empty(&self) -> bool {
        self.command_names.is_empty()
    }

    pub fn has(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    pub fn all_commands(&self) -> Vec<&Box<dyn InternalExecutable>> {
        self.command_names
            .iter()
            .map(|name| self.get_command(name).unwrap())
            .collect()
    }

    pub fn all_names(&self) -> Vec<&String> {
        self.command_names.iter().collect()
    }
}
