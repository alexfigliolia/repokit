use std::path::Path;

use alphanumeric_sort::sort_str_slice;
use colored::Colorize;
use inquire::{InquireError, Select, Text};

use crate::{
    executables::{
        internal_executable::InternalExecutable,
        internal_executable_definition::{
            InternalExecutableDefinition, InternalExecutableDefinitionInput,
        },
    },
    executor::executor::Executor,
    internal_commands::{help::Help, internal_registry::InternalRegistry},
    logger::logger::Logger,
    prompts::{bold_option::BoldOption, command_scope::CommandScope, inquire_theme::InquireTheme},
    repokit::repokit_runtime::RepoKitRuntime,
    validations::command_validations::CommandValidations,
};

#[derive(Clone)]
pub struct Interactive {
    pub definition: InternalExecutableDefinition,
}

impl Interactive {
    pub fn new() -> Interactive {
        Interactive {
            definition: InternalExecutableDefinition::define(InternalExecutableDefinitionInput {
                name: "interactive",
                short: "it",
                description: "Opens your repokit command library in interactive mode",
                args: [],
            }),
        }
    }

    pub fn prompt_scope(&self) -> Result<CommandScope, InquireError> {
        CommandScope::select(&Logger::with_info_prefix("Is the tool you're looking for one of repokit's internals, a registered command, or one defined in your config file?\n"))
            .with_render_config(InquireTheme::create())
            .prompt()
    }

    pub fn prompt_arguments(
        &self,
        command_name: &str,
        sub_command: Option<&str>,
    ) -> Result<String, InquireError> {
        let mut sub_command_log = "".to_string();
        if let Some(sub_command_name) = sub_command {
            sub_command_log = format!(" {sub_command_name}");
        }
        let result = Text::new(&Logger::with_info_prefix(&format!(
            "Please specify any command arguments you wish to execute {} {}{} with. You can press {} to omit arguments.\n",
            Logger::with_theme(|theme| theme.highlight("repokit")),
            Logger::with_theme(|theme| theme.highlight(command_name)),
            Logger::with_theme(|theme| theme.highlight(&sub_command_log)),
            Logger::with_theme(|theme| theme.highlight("(Enter)"))
        )))
        .with_formatter(&|v| format!("{}", v.to_owned().bold()))
        .with_render_config(InquireTheme::create())
        .prompt();
        println!();
        result
    }

    pub fn to_options(&self, scope: CommandScope, internals: &InternalRegistry) -> Vec<String> {
        let mut options: Vec<String> = Vec::new();
        match scope {
            CommandScope::Internal => {
                for name in &internals.command_names {
                    options.push(name.to_owned())
                }
            }
            CommandScope::Root => {
                let root_commands = RepoKitRuntime::with_runtime(|runtime| {
                    runtime.configuration.commands.to_owned()
                });
                if root_commands.is_empty() {
                    Logger::info("There are no commands registered in your configuration file");
                    Logger::exit_with_info(&format!(
                        "You can add root level commands using your {}'s {} property",
                        Logger::with_theme(|theme| theme.highlight("RepoKitConfig")),
                        Logger::with_theme(|theme| theme.highlight("commands")),
                    ));
                }
                for key in root_commands.keys() {
                    options.push(key.to_owned())
                }
            }
            CommandScope::Registered => {
                let externals = CommandValidations::collect_and_validate_externals();
                if externals.is_empty() {
                    Logger::exit_with_error(
                        "You do not have any registered commands in this repository",
                    );
                }
                for key in externals.keys() {
                    options.push(key.to_owned())
                }
            }
        }
        options
    }

    pub fn execute_internal_command(&self, command: &str, internals: &InternalRegistry) {
        if let Some(definition) = internals.get_command(command) {
            self.define(command);
            definition.help();
            println!();
            let mut arguments = "".to_owned();
            if let Some(args) = &definition.get_definition().args
                && !args.is_empty()
                && let Ok(args) = self.prompt_arguments(&definition.get_definition().name, None)
            {
                arguments = args;
            }
            let args_vector: Vec<String> = arguments.split(" ").map(|arg| arg.to_owned()).collect();
            self.log_command(
                &format!("repokit {}", definition.get_definition().name),
                &arguments,
            );
            definition.run(args_vector, internals);
            panic!();
        }
    }

    pub fn execute_root_command(&self, command: &str) {
        RepoKitRuntime::with_runtime(|runtime| {
            if let Some(definition) = runtime.configuration.commands.get(command)
                && let Ok(args) = self.prompt_arguments(command, None)
            {
                self.log_command(&definition.command, &args);
                Executor::with_stdio(format!("{} {}", definition.command, args), |cmd| {
                    cmd.current_dir(&runtime.typescript_library.install_path)
                });
                Logger::info("Done!");
                panic!();
            }
        });
    }

    pub fn execute_registered_command(&self, command: &str) {
        let externals = CommandValidations::collect_and_validate_externals();
        if let Some(definition) = externals.get(command) {
            self.define(command);
            Help::log_external_command(definition);
            println!();
            let mut options: Vec<String> = definition
                .commands
                .keys()
                .map(|key| key.to_owned())
                .collect();
            sort_str_slice(&mut options);
            if let Ok(sub_command) = Select::new(
                &Logger::with_info_prefix(&format!(
                    "Please select one of the {} commands\n",
                    definition.name
                )),
                self.to_bold(&options),
            )
            .with_render_config(InquireTheme::create())
            .prompt()
                && let Some(script) = definition.commands.get(sub_command.get())
                && let Ok(args) = self.prompt_arguments(command, Some(sub_command.get()))
            {
                let executable = format!("{} {}", script.command, args);
                if let Some(working_dir) = Path::new(&definition.location).parent() {
                    self.log_command(
                        &format!("repokit {} {}", definition.name, sub_command.get()),
                        &args,
                    );
                    Executor::with_stdio(executable, |cmd| cmd.current_dir(working_dir));
                    Logger::info("Done!");
                    panic!();
                }
            }
        }
    }

    pub fn define(&self, command: &str) {
        Logger::info(&format!(
            "Listing the definition for {}\n",
            Logger::with_theme(|theme| theme.highlight(command))
        ));
    }

    pub fn to_bold(&self, options: &[String]) -> Vec<BoldOption> {
        options
            .iter()
            .map(|opt| BoldOption(opt.to_owned()))
            .collect()
    }

    fn log_command(&self, command: &str, args: &str) {
        Logger::info("Running:");
        Logger::with_surrounding_space(|| {
            println!(
                "{}",
                Logger::with_theme(
                    |theme| theme.command(&format!("{}{command} {args}", Logger::indent(None),))
                )
                .bold()
            );
        });
    }
}

impl InternalExecutable for Interactive {
    fn run(&self, _args: Vec<String>, internals: &InternalRegistry) {
        if let Ok(desired_scope) = self.prompt_scope() {
            let mut options = self.to_options(desired_scope, internals);
            sort_str_slice(&mut options);
            let result: Result<BoldOption, InquireError> = Select::new(
                &Logger::with_info_prefix("Please select a command from the list of options\n"),
                self.to_bold(&options),
            )
            .with_render_config(InquireTheme::create())
            .prompt();
            println!();
            if let Ok(command) = result {
                match desired_scope {
                    CommandScope::Internal => {
                        self.execute_internal_command(command.get(), internals);
                    }
                    CommandScope::Root => {
                        self.execute_root_command(command.get());
                    }
                    CommandScope::Registered => {
                        self.execute_registered_command(command.get());
                    }
                }
            }
        }
    }

    fn get_definition(&self) -> &InternalExecutableDefinition {
        &self.definition
    }
}
