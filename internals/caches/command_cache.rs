use std::{
    fs::{create_dir_all, read_to_string, remove_file, write},
    path::PathBuf,
};

use futures::future::join_all;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::runtime;

use crate::{
    context::{
        git_scope::FileStatus, typescript_library_installation::TypeScriptLibraryInstallation,
    },
    logger::logger::Logger,
    post_processing::post_processor::PostProcessor,
    repokit::{repokit_command::RepoKitCommand, repokit_runtime::RepoKitRuntime},
};

pub static DIRECTORY: &str = ".commands";

#[derive(Clone)]
pub struct CommandCache {
    pub cache_root: Option<PathBuf>,
    pub cache_directory: Option<PathBuf>,
}

impl CommandCache {
    pub fn new(cache_root: &Option<PathBuf>) -> Self {
        if let Some(root) = cache_root {
            let cache_directory = root.join(DIRECTORY);
            if !cache_directory.exists() {
                let _ = create_dir_all(&cache_directory);
            }
            if cache_directory.exists() {
                return Self {
                    cache_root: Some(root.to_owned()),
                    cache_directory: Some(root.join(DIRECTORY)),
                };
            }
        }
        Self {
            cache_directory: None,
            cache_root: cache_root.clone(),
        }
    }

    pub fn cache_all(&self, commands: &[RepoKitCommand], commit: &Option<String>) -> bool {
        if let Some(cache_directory) = &self.cache_directory
            && let Some(commit_hash) = commit
        {
            let runtime = runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap();
            let mut handles = Vec::new();
            for command in commands {
                let hash_clone = commit_hash.clone();
                let dir_clone = cache_directory.clone();
                let command_clone = command.clone();
                let file_name = self.file_name(&command.name);
                handles.push(runtime.spawn(async move {
                    if let Ok(bytes) = serde_json::to_vec(&RepoKitCommandCacheEntry {
                        command: command_clone,
                        commit_hash: hash_clone,
                    }) {
                        let _ = write(dir_clone.join(file_name), bytes);
                    }
                }));
            }
            runtime.block_on(join_all(handles));
            return true;
        }
        false
    }

    pub fn cache_command(&self, command: RepoKitCommand) -> Option<()> {
        let command_name = &command.name.to_owned();
        if let Some(cache_directory) = &self.cache_directory
            && let Some(commit_hash) =
                RepoKitRuntime::with_runtime(|runtime| runtime.git.head_commit_hash.to_owned())
            && let Ok(json) = serde_json::to_string(&RepoKitCommandCacheEntry {
                command,
                commit_hash,
            })
        {
            let file_path = cache_directory.join(self.file_name(command_name));
            if write(file_path, json).is_ok() {
                return Some(());
            }
        }
        None
    }

    pub fn read_command(
        &self,
        command_name: &str,
        runtime: &RepoKitRuntime,
    ) -> Option<RepoKitCommand> {
        if let Some(cache_directory) = &self.cache_directory {
            let file_path = cache_directory.join(self.file_name(command_name));
            if file_path.exists()
                && let Ok(value) = read_to_string(&file_path)
                && let Ok(cache_entry) = serde_json::from_str::<RepoKitCommandCacheEntry>(&value)
            {
                return self.get_cache_entry_status(file_path, &cache_entry, runtime);
            }
        }
        None
    }

    fn get_cache_entry_status(
        &self,
        file_path: PathBuf,
        cache_entry: &RepoKitCommandCacheEntry,
        runtime: &RepoKitRuntime,
    ) -> Option<RepoKitCommand> {
        let (status1, status2) = runtime
            .git
            .is_file_path_dirty(&cache_entry.commit_hash, &cache_entry.command.location);
        let iterator = [status1, status2];
        for status in iterator {
            match status {
                FileStatus::Invalid => {
                    let path_clone = file_path.clone();
                    PostProcessor::get().register_task(move || {
                        let _ = remove_file(&path_clone);
                    });
                }
                FileStatus::ReparseFromNewPath(path_to_parse) => {
                    return self
                        .parse_and_cache_background(&path_to_parse, &runtime.typescript_library);
                }
                FileStatus::ReparseFromOriginalPath => {
                    Logger::info(&cache_entry.command.location);
                    return self.parse_and_cache_background(
                        &cache_entry.command.location,
                        &runtime.typescript_library,
                    );
                }
                FileStatus::Valid => {}
            }
        }
        Some(cache_entry.command.to_owned())
    }

    pub fn parse_and_cache_background(
        &self,
        path: &str,
        installation: &TypeScriptLibraryInstallation,
    ) -> Option<RepoKitCommand> {
        let parse_result = installation.parse_command(path);
        if let Some(command) = parse_result.clone() {
            let this = self.clone();
            PostProcessor::get().register_task(move || {
                this.cache_command(command.clone());
            });
        }
        parse_result
    }

    fn file_name(&self, name: &str) -> String {
        format!("{}.json", name)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, JsonSchema)]
pub struct RepoKitCommandCacheEntry {
    pub command: RepoKitCommand,
    pub commit_hash: String,
}
