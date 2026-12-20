use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

use ignore::WalkBuilder;

use crate::{
    context::typescript_library_installation::CONFIG_FILE_NAME,
    executables::internal_executable_definition::InternalExecutableDefinition,
    file_walker::command_walker::TSCommandVisitorBuilder,
    internal_commands::internal_registry::{InternalCommandRegistry, InternalRegistry},
    logger::logger::Logger,
    post_processing::post_processor::PostProcessor,
    repokit::{repokit_command::RepoKitCommand, repokit_runtime::RepoKitRuntime},
};

pub struct CommandValidations;

impl CommandValidations {
    pub fn collect_and_validate_internals() -> InternalRegistry {
        let internals = InternalCommandRegistry::new().get_all();
        CommandValidations::detect_collisions_between_internals_and_root_commands(&internals);
        internals
    }

    pub fn collect_and_validate_externals() -> HashMap<String, RepoKitCommand> {
        let command_paths = Arc::new(Mutex::new(Vec::new()));
        RepoKitRuntime::with_runtime(|runtime| {
            let mut visitor = TSCommandVisitorBuilder::new(
                &runtime.typescript_library.install_path,
                &command_paths,
            );
            WalkBuilder::new(&runtime.typescript_library.install_path)
                .build_parallel()
                .visit(&mut visitor);
        });
        let externals = RepoKitRuntime::with_runtime(|runtime| {
            runtime
                .typescript_library
                .parse_commands(&command_paths.lock().unwrap())
        });
        let all = RepoKitRuntime::with_runtime(|runtime| {
            [&externals[..], &runtime.configuration.third_party[..]].concat()
        });
        let (commands, _) =
            CommandValidations::detect_collisions_between_root_commands_and_externals(&all);
        // if collisions.is_empty() {
        PostProcessor::get().register_task(move || {
            RepoKitRuntime::with_runtime(|runtime| {
                runtime
                    .caches
                    .command_cache
                    .cache_all(&externals, &runtime.git.head_commit_hash);
            })
        });
        // }
        commands
    }

    pub fn detect_collisions_between_internals_and_externals(
        internals: &InternalRegistry,
        externals: &HashMap<String, RepoKitCommand>,
    ) {
        for (name, command) in externals {
            if internals.has(name) {
                Logger::info(
                    format!(
                        "I encountered a command named {} that conflicts with one of my internals",
                        Logger::with_theme(|theme| theme.highlight(name)),
                    )
                    .as_str(),
                );
                Logger::info("Here's where it's located:");
                Logger::log_file_path(&command.location);
                Logger::exit_with_info("Please rename it");
            }
        }
    }

    fn detect_collisions_between_internals_and_root_commands(internals: &InternalRegistry) {
        for name in &internals.command_names {
            let &InternalExecutableDefinition { name, short, .. } =
                &internals.get_command(name).unwrap().get_definition();
            if RepoKitRuntime::with_runtime(|runtime| {
                runtime.configuration.commands.contains_key(name)
                    || runtime.configuration.commands.contains_key(short)
            }) {
                Logger::info(
                    format!(
                        "I encountered a command named {} in your {} file that conflicts with one of my internals",
                        Logger::with_theme(|theme|theme.highlight(name)),
                        Logger::with_theme(|theme|theme.highlight(CONFIG_FILE_NAME)),
                    )
                    .as_str(),
                );
                Logger::exit_with_info("Please rename it");
            }
        }
    }

    fn detect_collisions_between_root_commands_and_externals(
        externals: &[RepoKitCommand],
    ) -> (HashMap<String, RepoKitCommand>, HashSet<String>) {
        RepoKitRuntime::with_runtime(|runtime| {
            let mut collisions = HashSet::new();
            let mut map: HashMap<String, RepoKitCommand> = HashMap::new();
            for command in externals {
                if map.contains_key(&command.name) {
                    collisions.insert(command.name.clone());
                    let original = map.get(&command.name).unwrap();
                    CommandValidations::on_external_duplicate_collision(
                        command,
                        &original.location,
                    );
                }
                map.insert(command.name.clone(), command.clone());
                if runtime.configuration.commands.contains_key(&command.name) {
                    CommandValidations::on_external_root_collision(command);
                }
            }
            (map, collisions)
        })
    }

    fn on_external_root_collision(command: &RepoKitCommand) {
        Logger::info(format!(
                "I encountered a package command named {} that conflicts with a command in your {} file",
                Logger::with_theme(|theme|theme.highlight(&command.name)),
                Logger::with_theme(|theme|theme.highlight(CONFIG_FILE_NAME))
            )
            .as_str(),
        );
        Logger::info("Here's where it's located:");
        Logger::log_file_path(&command.location);
        Logger::info("Please rename one of these");
    }

    fn on_external_duplicate_collision(command: &RepoKitCommand, collision_path: &str) {
        Logger::info(
            format!(
                "I encountered two packages with the name {}",
                Logger::with_theme(|theme| theme.highlight(&command.name)),
            )
            .as_str(),
        );
        Logger::info("Here's where they're located:\n");
        println!(
            "{}1. {}",
            Logger::indent(None),
            Logger::with_theme(|theme| theme.highlight(collision_path))
        );
        println!(
            "{}2. {}\n",
            Logger::indent(None),
            Logger::with_theme(|theme| theme.highlight(&command.location))
        );
        Logger::info("Please rename one of these");
    }
}
