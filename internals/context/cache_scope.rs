use dircpy::copy_dir;
use directories::ProjectDirs;
use sha2::{Digest, Sha256};
use std::{
    env::home_dir,
    fs::{create_dir_all, rename},
    path::{Path, PathBuf},
};
use tokio::{join, runtime::Runtime, task::JoinHandle};

use crate::{
    caches::{
        command_cache::CommandCache, git_notifier_cache::GitNotifierCache,
        settings_cache::SettingsCache,
    },
    context::{git_scope::GitScope, installation_scope::InstallationScope},
};

use crate::caches::file_cache::FileCache;

#[derive(Clone)]
pub struct CacheScope {
    pub command_cache: CommandCache,
    pub settings_cache: SettingsCache,
}

static CACHE_DIRECTORY: &str = ".repokit_cache";

impl CacheScope {
    pub async fn new(
        git_scope: &GitScope,
        installation_scope: &InstallationScope,
        runtime: &Runtime,
    ) -> Self {
        let cache_directory = CacheScope::resolve_cache_path(git_scope, installation_scope);
        let (settings_cache, git_notifier_cache, command_cache) = join!(
            CacheScope::thread_spawn(&cache_directory, runtime, |dir| SettingsCache::spawn(
                dir,
                ()
            )),
            CacheScope::thread_spawn(&cache_directory, runtime, |dir| GitNotifierCache::spawn(
                dir,
                ()
            )),
            CacheScope::thread_spawn(&cache_directory, runtime, |dir| CommandCache::new(&dir)),
        );
        let git_notifier = git_notifier_cache.unwrap();
        if !git_notifier.notification_state && git_scope.root_commit_hash.is_none() {
            git_notifier.notify()
        }
        CacheScope {
            command_cache: command_cache.unwrap(),
            settings_cache: settings_cache.unwrap(),
        }
    }

    fn thread_spawn<F, T>(
        cache_directory: &Option<PathBuf>,
        runtime: &Runtime,
        mut operation: F,
    ) -> JoinHandle<T>
    where
        F: FnMut(Option<PathBuf>) -> T + Send + 'static,
        T: Send + 'static,
    {
        let clone = cache_directory.clone();
        runtime.spawn(async move { operation(clone) })
    }

    fn encode_install_path(path: &Path) -> String {
        let mut hasher = Sha256::new();
        let path_string = path.to_string_lossy();
        hasher.update(path_string.as_bytes());
        let result: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        result.to_lowercase()
    }

    fn resolve_cache_path(
        git_scope: &GitScope,
        installation_scope: &InstallationScope,
    ) -> Option<PathBuf> {
        let encoded_install_path =
            CacheScope::encode_install_path(&installation_scope.install_path);
        let repository_cache_directory = if let Some(hash) = &git_scope.root_commit_hash {
            hash
        } else {
            &encoded_install_path
        };
        if let Some(repokit_cache_directory) =
            CacheScope::resolve_cache_directory(repository_cache_directory)
        {
            let target_cache_path = repokit_cache_directory.join(repository_cache_directory);
            let encoded_cache_path = repokit_cache_directory.join(&encoded_install_path);
            if encoded_cache_path.exists() && repository_cache_directory != &encoded_install_path {
                let _ = rename(&encoded_cache_path, &target_cache_path);
            }
            if target_cache_path.exists() {
                return Some(target_cache_path);
            }
            if create_dir_all(&target_cache_path).is_ok() {
                return Some(target_cache_path);
            }
        }
        None
    }

    fn resolve_cache_directory(repository_directory: &str) -> Option<PathBuf> {
        if let Some(home) = home_dir() {
            let legacy_cache_path = home.join(CACHE_DIRECTORY);
            let legacy_repository_cache = home.join(CACHE_DIRECTORY).join(repository_directory);
            if let Some(cache_path) = CacheScope::create_cache_path() {
                let target_cache_dir = cache_path.join(repository_directory);
                if legacy_repository_cache.exists()
                    && copy_dir(&legacy_repository_cache, &target_cache_dir).is_err()
                {
                    return Some(legacy_cache_path);
                }
                return Some(cache_path);
            }
        }
        None
    }

    fn create_cache_path() -> Option<PathBuf> {
        let dirs = ProjectDirs::from("com", "repokit", "core").unwrap();
        let cache = dirs.cache_dir();
        if cache.exists() {
            return Some(cache.to_owned());
        }
        if create_dir_all(cache).is_ok() {
            return Some(cache.to_owned());
        }
        None
    }
}
