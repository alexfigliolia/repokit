use std::{collections::HashMap, env::args, path::Path};

use crate::{
    executables::executable_meta::ExecutableMeta,
    executor::executor::Executor,
    internal_commands::{help::Help, internal_registry::InternalRegistry},
    logger::logger::Logger,
    repokit::{repokit_command::RepoKitCommand, repokit_runtime::RepoKitRuntime},
    validations::command_validations::CommandValidations,
};

pub struct RepoKit {}

impl RepoKit {
    pub fn new() -> RepoKit {
        Logger::initialize();
        RepoKit {}
    }

    pub fn invoke(&self) -> Option<i32> {
        let (command, args) = self.parse();
        let internals = CommandValidations::collect_and_validate_internals();
        if let Some(internal_command) = internals.get_command(&command) {
            internal_command.run(args, &internals);
            return None;
        }
        if let Some(exit) = RepoKitRuntime::with_runtime(|runtime| {
            if let Some(root_script) = runtime.configuration.commands.get(&command) {
                return Executor::with_stdio(
                    format!("{} {}", root_script.command, args.join(" ")),
                    |cmd| cmd.current_dir(&runtime.typescript_library.install_path),
                )
                .code();
            }
            None
        }) {
            return Some(exit);
        }
        if let Some(cached_command) = RepoKitRuntime::with_runtime(|runtime| {
            runtime
                .caches
                .command_cache
                .read_command(&command, &runtime)
        }) {
            return self.execute_registered_command(&cached_command, &args);
        }
        let externals = CommandValidations::collect_and_validate_externals();
        CommandValidations::detect_collisions_between_internals_and_externals(
            &internals, &externals,
        );
        if let Some(interface) = externals.get(&command) {
            return self.execute_registered_command(interface, &args);
        }
        self.command_not_found(&command, &internals);
        None
    }

    fn parse(&self) -> (String, Vec<String>) {
        let argv: Vec<String> = args().collect();
        if argv.len() < 2 {
            let (internals, _externals) = self.collect_and_validate();
            Help::list_all(&internals);
            panic!();
        }
        let command = &argv[1];
        let args = &(&argv)[2..];
        (command.clone(), args.to_vec())
    }

    fn collect_and_validate(&self) -> (InternalRegistry, HashMap<String, RepoKitCommand>) {
        let internals = CommandValidations::collect_and_validate_internals();
        let externals = CommandValidations::collect_and_validate_externals();
        CommandValidations::detect_collisions_between_internals_and_externals(
            &internals, &externals,
        );
        (internals, externals)
    }

    fn command_not_found(&self, command: &str, internals: &InternalRegistry) {
        Help::list_all(internals);
        Logger::info(
            format!(
                "I'm not aware of a command named {}",
                Logger::with_theme(|theme| theme.highlight(command))
            )
            .as_str(),
        );
        Logger::info(&format!(
            "You can run {} or {} to find command definitions in your toolchain",
            Logger::with_theme(|theme| theme.command("repokit list <scope>")),
            Logger::with_theme(|theme| theme.command("repokit search <query>")),
        ));
    }

    fn subcommand_not_found(&self, command: &RepoKitCommand, sub_command: &str) {
        Logger::info(
            format!(
                "The command {} was not found on {}",
                Logger::with_theme(|theme| theme.highlight(sub_command)),
                Logger::with_theme(|theme| theme.highlight(&command.name))
            )
            .as_str(),
        );
        Logger::info(
            format!(
                "Here are the commands that belong to {}",
                Logger::with_theme(|theme| theme.highlight(&command.name))
            )
            .as_str(),
        );
        Help::log_external_subcommands(&command.commands, 3);
    }

    fn log_external_command(&self, command: &RepoKitCommand) {
        Logger::info(
            format!(
                "Listing available commands for {}\n",
                Logger::with_theme(|theme| theme.command(&command.name))
            )
            .as_str(),
        );
        Help::log_external_subcommands(&command.commands, 3);
        println!();
        Logger::info(&Logger::with_theme(|theme| {
            format!(
                "Execute any {} workflow by running",
                theme.sub_command(&command.name)
            )
        }));
        Help::log_command_usage(command);
    }

    fn working_directory_not_found(&self, interface: &RepoKitCommand, executable: &str) {
        Logger::info("I was unable to determine the working directory for this command");
        Logger::info(
            format!(
                "This typically indicates a bug within {}",
                Logger::with_theme(|theme| theme.highlight("Repokit"))
            )
            .as_str(),
        );
        Logger::info("Please file an issue at");
        Logger::log_issue_link();
        Logger::info("To run this command from your terminal, you can run:");
        Logger::log_file_path(executable);
        Logger::info("From the parent directory of");
        Logger::log_file_path(&interface.location);
        panic!();
    }

    fn execute_registered_command(&self, command: &RepoKitCommand, args: &[String]) -> Option<i32> {
        if args.is_empty() {
            self.log_external_command(command);
            return None;
        }
        let sub_command = &args[0];
        if let Some(script) = command.commands.get(sub_command) {
            let executable = format!("{} {}", script.command, args[1..].join(" "));
            if let Some(working_dir) = Path::new(&command.location).parent() {
                ExecutableMeta::registered(command, sub_command);
                return Executor::with_stdio(executable, |cmd| cmd.current_dir(working_dir)).code();
            }
            self.working_directory_not_found(command, &executable);
            return None;
        }
        self.subcommand_not_found(command, sub_command);
        None
    }
}
