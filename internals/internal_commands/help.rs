use colored::Colorize;
use std::collections::HashMap;

use alphanumeric_sort::{sort_slice_by_str_key, sort_str_slice};

use crate::{
    executables::{
        internal_executable::InternalExecutable,
        internal_executable_definition::InternalExecutableDefinition,
    },
    internal_commands::internal_registry::InternalRegistry,
    logger::logger::Logger,
    repokit::{
        command_definition::CommandDefinition, repokit_command::RepoKitCommand,
        repokit_config::RootCommand, repokit_template::RepoKitTemplate,
    },
    themes::theme::Theme,
};

pub struct Help;

impl Help {
    pub fn list_all(internals: &InternalRegistry, _externals: &HashMap<String, RepoKitCommand>) {
        Help::log_internal_commands(internals);
        Logger::info("Execute any command by running:");
        Logger::log_file_path(&Logger::with_theme(|theme| {
            format!("{}", theme.command("repokit <command> <args>").bold())
        }));
    }

    pub fn log_internal_command(command: &InternalExecutableDefinition) {
        Help::log_command_name_and_description(
            &command.name,
            Some(&command.short),
            &command.description,
            None,
        );
        Help::log_args(&command.args, None);
    }

    pub fn log_root_command(command: &RootCommand) {
        Help::log_command_name_and_description(&command.name, None, &command.description, None);
        Help::log_args(&command.args, None)
    }

    pub fn log_template(template: &RepoKitTemplate) {
        Logger::with_theme(|theme| {
            println!(
                "{}{} {}",
                Logger::indent(Some(3)),
                theme.command(&template.name),
                theme.description(&template.description),
            );
        });
        println!();
        Help::log_external_subcommands(&template.commands, 6);
        if !template.owner.is_empty() {
            Logger::with_theme(|theme| {
                println!(
                    "\n{}{}{}",
                    Logger::indent(Some(9)),
                    theme.description("Owned by: "),
                    Logger::cyan(&template.owner),
                );
            });
        }
    }

    pub fn log_external_command(command: &RepoKitCommand) {
        Help::log_command_name_and_description(&command.name, None, &command.description, None);
        println!();
        Help::log_external_subcommands(&command.commands, 6);
        if !command.owner.is_empty() {
            Logger::with_theme(|theme| {
                println!(
                    "\n{}{}{}",
                    Logger::indent(Some(9)),
                    theme.description("Owned by: "),
                    Logger::cyan(&command.owner),
                );
            });
        }
    }

    pub fn log_external_subcommands(map: &HashMap<String, CommandDefinition>, indentation: i32) {
        for (name, command) in map {
            Logger::with_theme(|theme| {
                println!(
                    "{}{}: {}",
                    Logger::indent(Some(indentation)),
                    theme.sub_command(name),
                    theme.description(&command.description),
                );
            });
            Help::log_args(&command.args, Some(indentation + 3));
        }
    }

    pub fn log_internal_commands(internals: &InternalRegistry) {
        if internals.is_empty() {
            return;
        }
        let sorted_internals = Help::sort_internal(internals);
        Logger::space_around("Internal Commands:");
        for internal in sorted_internals {
            Help::log_internal_command(internal.get_definition());
            println!();
        }
    }

    pub fn log_root_commands(root_commands: &HashMap<String, CommandDefinition>) {
        if root_commands.is_empty() {
            return Logger::info(
                "There are no project level commands listed in your RepoKit configuration",
            );
        }
        Logger::info("Project Level Commands:");
        Logger::with_surrounding_space(|| {
            let sorted_commands = Help::sort_root_commands(root_commands);
            for command in sorted_commands {
                Help::log_root_command(&command);
            }
        });
    }

    pub fn log_templates(templates: &[RepoKitTemplate]) {
        if templates.is_empty() {
            return Logger::info("There are no templates configured in your RepoKit configuration");
        }
        let sorted_templates = Help::sort_templates(templates);
        Logger::info("Registered Templates:");
        println!();
        for template in sorted_templates {
            Help::log_template(template);
            println!();
        }
    }

    pub fn log_external_commands(externals: &HashMap<String, RepoKitCommand>) {
        if externals.is_empty() {
            Logger::info(
                "You have no registered commands in your repository. To register a command you can run",
            );
            return Logger::log_file_path("repokit register ./path/to/desired/command/location");
        }
        let sorted_externals = Help::sort_external(externals);
        Logger::info("Registered Commands:");
        println!();
        for external in sorted_externals {
            Help::log_external_command(external);
            println!();
        }
    }

    pub fn log_command_usage(command: &RepoKitCommand) {
        Logger::with_surrounding_space(|| {
            Logger::with_theme(|theme| {
                let sub_commands: Vec<String> =
                    command.commands.keys().map(|str| str.to_owned()).collect();
                let mut args = "";
                if command
                    .commands
                    .values()
                    .any(|definition| definition.args.is_some())
                {
                    args = " <args>";
                }
                println!(
                    "{}{}",
                    Logger::indent(Some(4)),
                    theme
                        .command(&format!(
                            "repokit {} <| {} |>{}",
                            command.name,
                            sub_commands.join(" | "),
                            args
                        ))
                        .bold()
                );
            })
        });
    }

    fn log_command_name_and_description(
        name: &str,
        short: Option<&str>,
        description: &str,
        runtime_theme: Option<&Theme>,
    ) {
        let printer = |theme: &Theme| {
            if let Some(short_alias) = short {
                println!(
                    "{}{} {} {}",
                    Logger::indent(Some(3)),
                    theme.command(name),
                    theme.command(&format!("({short_alias})")),
                    theme.description(description),
                );
            } else {
                println!(
                    "{}{} {}",
                    Logger::indent(Some(3)),
                    theme.command(name),
                    theme.description(description),
                );
            }
        };
        if let Some(theme) = runtime_theme {
            return printer(theme);
        }
        Logger::with_theme(|theme| printer(theme));
    }

    fn log_args(map: &Option<HashMap<String, String>>, indentation: Option<i32>) {
        Logger::with_theme(|theme| {
            if let Some(args) = map {
                for (name, description) in args {
                    println!(
                        "{}{} {}",
                        Logger::indent(Some(indentation.unwrap_or(6))),
                        theme.arg(name),
                        theme.description(description)
                    );
                }
            }
        });
    }

    fn sort_internal(commands: &InternalRegistry) -> Vec<&Box<dyn InternalExecutable>> {
        let mut vector = commands.all_names();
        sort_str_slice(&mut vector);
        vector
            .iter()
            .map(|name| commands.get_command(name).unwrap())
            .collect()
    }

    fn sort_external(commands: &HashMap<String, RepoKitCommand>) -> Vec<&RepoKitCommand> {
        let mut vector: Vec<&RepoKitCommand> = (commands).values().collect();
        sort_slice_by_str_key(&mut vector, |x| &x.name);
        vector
    }

    fn sort_root_commands(commands: &HashMap<String, CommandDefinition>) -> Vec<RootCommand> {
        let mut vector: Vec<&String> = (commands).keys().collect();
        sort_str_slice(&mut vector);
        vector
            .iter()
            .map(|&name| {
                RootCommand::from(
                    name,
                    commands
                        .get(name)
                        .expect("iteration is over known keys only"),
                )
            })
            .collect()
    }

    fn sort_templates(templates: &[RepoKitTemplate]) -> &[RepoKitTemplate] {
        let mut clone = templates.to_vec();
        sort_slice_by_str_key(&mut clone, |x| &x.name);
        templates
    }
}
