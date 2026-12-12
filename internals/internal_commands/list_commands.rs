use std::collections::HashMap;

use crate::{
    executables::{
        internal_executable::InternalExecutable,
        internal_executable_definition::{
            InternalExecutableDefinition, InternalExecutableDefinitionInput,
        },
    },
    internal_commands::{help::Help, internal_registry::InternalRegistry},
    logger::logger::Logger,
    repokit::{repokit_command::RepoKitCommand, repokit_runtime::RepoKitRuntime},
    validations::command_validations::CommandValidations,
};

#[derive(Clone)]
pub struct ListCommands {
    pub definition: InternalExecutableDefinition,
}

static SCOPES: [&str; 5] = ["internal", "registered", "root", "templates", "<owner>"];

impl ListCommands {
    pub fn new() -> ListCommands {
        ListCommands {
            definition: InternalExecutableDefinition::define(InternalExecutableDefinitionInput {
                name: "list",
                short: "li",
                description: "List commands based on their scope of definition",
                args: [(
                    "<scope>",
                    format!(
                        "The scope of the commands you wish to list. Specify one of {}",
                        Logger::with_theme(|theme| theme.highlight(SCOPES.join(" | ").as_str()))
                    )
                    .as_str(),
                )],
            }),
        }
    }

    fn exit_on_invalid_scope(&self) {
        Logger::exit_with_info(
            format!(
                "Please specify the scope of commands to list. Select one of {}",
                Logger::with_theme(|theme| theme.highlight(SCOPES.join(" | ").as_str()))
            )
            .as_str(),
        );
    }
}

impl InternalExecutable for ListCommands {
    fn run(&self, args: Vec<String>, internals: &InternalRegistry) {
        if args.is_empty() {
            return self.exit_on_invalid_scope();
        }
        let query = args[0].as_str();
        let scope = &query.to_lowercase();
        if scope == SCOPES[0] {
            return Help::log_internal_commands(internals);
        }
        if scope == SCOPES[3] {
            return RepoKitRuntime::with_runtime(|runtime| {
                Help::log_templates(&runtime.configuration.templates)
            });
        }
        if scope == SCOPES[2] {
            return RepoKitRuntime::with_runtime(|runtime| {
                if !runtime.configuration.commands.is_empty() {
                    Logger::info("Root Commands:\n\n");
                    Help::log_root_commands(&runtime.configuration.commands)
                } else {
                    Logger::info("There are no commands registered in your RepoKit configuration");
                }
            });
        }
        let registered_commands = CommandValidations::collect_and_validate_externals();
        if scope == SCOPES[1] {
            return Help::log_external_commands(&registered_commands);
        }
        let full_query = args.join(" ");
        let full_scope = &full_query.to_lowercase();
        Logger::info("Searching registered commands");
        let matches: HashMap<String, RepoKitCommand> = registered_commands
            .iter()
            .filter_map(|(name, x)| {
                if x.owner.to_lowercase().contains(full_scope) {
                    return Some((name.clone(), x.clone()));
                }
                None
            })
            .collect();
        if matches.is_empty() {
            Logger::exit_with_info(
                format!(
                    "I could not find any commands matching {}",
                    Logger::with_theme(|theme| theme.highlight(&full_query))
                )
                .as_str(),
            );
        }
        Help::log_external_commands(&matches);
    }

    fn get_definition(&self) -> &InternalExecutableDefinition {
        &self.definition
    }
}
