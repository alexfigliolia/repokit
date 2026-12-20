use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

use futures::join;
use regex::Regex;
use tokio::runtime;

use crate::{context::async_scope::AsyncScope, executor::executor::Executor};

pub static GIT_DIFF_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s?(?P<modifier>\S+)\s+(?:(?P<original>.+) -> )?(?P<path>.+)"#).unwrap()
});

pub enum FileStatus {
    Valid,
    Invalid,
    ReparseFromOriginalPath,
    ReparseFromNewPath(String),
}

#[derive(Clone)]
pub struct GitScope {
    pub root_path: Option<PathBuf>,
    pub root_commit_hash: Option<String>,
    pub head_commit_hash: Option<String>,
}

impl AsyncScope<(Option<PathBuf>, Option<String>, Option<String>)> for GitScope {
    async fn new() -> Self {
        let (root_path, root_commit_hash, head_commit_hash) = GitScope::resolve().await;
        Self {
            root_path,
            root_commit_hash,
            head_commit_hash,
        }
    }

    async fn resolve() -> (Option<PathBuf>, Option<String>, Option<String>) {
        join!(
            GitScope::find_root(),
            async { GitScope::exec_with_non_empty_result("git rev-list --parents HEAD | tail -1") },
            async { GitScope::exec_with_non_empty_result("git rev-parse HEAD") },
        )
    }
}

impl GitScope {
    async fn find_root() -> Option<PathBuf> {
        if let Some(root) = GitScope::exec_with_non_empty_result("git rev-parse --show-toplevel") {
            let path = Path::new(&root);
            if path.exists() {
                return Some(path.to_path_buf());
            }
        }
        None
    }

    pub fn is_file_path_dirty(&self, commit_hash: &str, target: &str) -> (FileStatus, FileStatus) {
        let pool = runtime::Builder::new_multi_thread().build().unwrap();
        let target_clone_1 = target.to_owned();
        let target_clone_2 = target.to_owned();
        let git_status_handle = pool.spawn(async move {
            GitScope::file_status_from_diff(
                "git status --porcelain -uall | grep -E '.ts|.gitignore'",
                &target_clone_1,
            )
        });
        let commit_hash_clone = commit_hash.to_owned();
        let git_diff_handle = pool.spawn(async move {
            GitScope::file_status_from_diff(
                &format!(
                    "git diff --name-status {} HEAD | grep .ts",
                    commit_hash_clone
                ),
                &target_clone_2,
            )
        });
        let (git_status_result, git_diff_result) =
            pool.block_on(async { tokio::join!(git_status_handle, git_diff_handle) });
        (git_status_result.unwrap(), git_diff_result.unwrap())
    }

    pub fn file_status_from_diff(git_diff: &str, target: &str) -> FileStatus {
        if let Some(stdout) = GitScope::exec_with_non_empty_result(git_diff) {
            let result = GIT_DIFF_REGEX.captures_iter(&stdout);
            for capture in result {
                if let Some(modifier) = capture.name("modifier") {
                    let change_type = modifier.as_str();
                    if let Some(destination) = capture.name("path") {
                        let destination_path = destination.as_str().to_owned();
                        if let Some(original_path) = capture.name("original")
                            && original_path.as_str() == target
                        {
                            return FileStatus::ReparseFromNewPath(destination_path);
                        }
                        if destination_path == target {
                            if change_type == "D" {
                                return FileStatus::Invalid;
                            }
                            return FileStatus::ReparseFromOriginalPath;
                        }
                    }
                }
            }
        }
        FileStatus::Valid
    }

    fn exec_with_non_empty_result(command: &str) -> Option<String> {
        if let Some(result) = Executor::exec_with_stdout(command, |cmd| cmd)
            && !result.is_empty()
        {
            return Some(result);
        }
        None
    }
}
