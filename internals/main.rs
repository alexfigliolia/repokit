use std::{panic, process::ExitCode};

use crate::{
    post_processing::post_processor::PostProcessor,
    repokit::repokit::RepoKit,
};

mod argv;
mod caches;
mod context;
mod executables;
mod executor;
mod file_walker;
mod internal_commands;
mod internal_filesystem;
mod logger;
mod post_processing;
mod prompts;
mod repokit;
mod themes;
mod typescript_library;
mod validations;

fn main() -> ExitCode {
    panic::set_hook(Box::new(|_| {}));
    let result = panic::catch_unwind(|| RepoKit::new().invoke());
    PostProcessor::get().flush();
    if let Ok(exit_code) = result
        && let Some(code) = exit_code
    {
        return ExitCode::from(code as u8);
    }
    ExitCode::default()
}
