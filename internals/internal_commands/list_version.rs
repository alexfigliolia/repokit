
use crate::{
    executables::{
        internal_executable::InternalExecutable,
        internal_executable_definition::{
            InternalExecutableDefinition, InternalExecutableDefinitionInput,
        },
    },
    internal_commands::internal_registry::InternalRegistry,
    logger::logger::Logger,
};

pub static REPOKIT_VERSION: &str = "5.5.1";

#[derive(Clone)]
pub struct ListVersion {
    pub definition: InternalExecutableDefinition,
}

impl ListVersion {
    pub fn new() -> ListVersion {
        ListVersion {
            definition: InternalExecutableDefinition::define(InternalExecutableDefinitionInput {
                name: "version",
                short: "v",
                description: "Lists the version of repokit running in this repository",
                args: [],
            }),
        }
    }
}

impl InternalExecutable for ListVersion {
    fn run(&self, _: Vec<String>, _: &InternalRegistry) {
        Logger::info("Fetching the installed version of repokit");
        Logger::info(
            format!(
                "{}",
                Logger::with_theme(|theme| theme.highlight(REPOKIT_VERSION))
            )
            .as_str(),
        );
    }

    fn get_definition(&self) -> &InternalExecutableDefinition {
        &self.definition
    }
}
