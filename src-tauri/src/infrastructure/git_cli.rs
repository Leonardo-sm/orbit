use std::{
    path::{Path, PathBuf},
    process::Command,
};

use crate::domain::WorktreeState;

#[derive(Debug, Clone)]
pub struct GitInspection {
    pub root: PathBuf,
    pub name: String,
    pub branch: String,
    pub state: WorktreeState,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct GitCli;

impl GitCli {
    pub fn inspect(&self, candidate: &Path) -> Result<GitInspection, GitCliError> {
        let root = self.output(candidate, ["rev-parse", "--show-toplevel"])?;
        let root = PathBuf::from(root);
        let name =
            root.file_name().and_then(|value| value.to_str()).unwrap_or("Repositório").to_owned();
        let branch = self.output(&root, ["branch", "--show-current"])?;
        let state = if self.output(&root, ["status", "--porcelain=v1"])?.is_empty() {
            WorktreeState::Clean
        } else {
            WorktreeState::Dirty
        };
        Ok(GitInspection {
            root,
            name,
            branch: if branch.is_empty() { "HEAD".to_owned() } else { branch },
            state,
        })
    }

    pub fn branch_is_valid(&self, root: &Path, branch: &str) -> Result<bool, GitCliError> {
        let status = Command::new("git")
            .current_dir(root)
            .args(["check-ref-format", "--branch", branch])
            .status()
            .map_err(GitCliError::Io)?;
        Ok(status.success())
    }
    pub fn branch_exists(&self, root: &Path, branch: &str) -> Result<bool, GitCliError> {
        let status = Command::new("git")
            .current_dir(root)
            .args(["show-ref", "--verify", "--quiet", &format!("refs/heads/{branch}")])
            .status()
            .map_err(GitCliError::Io)?;
        Ok(status.success())
    }
    pub fn create_worktree(
        &self,
        root: &Path,
        target: &Path,
        branch: &str,
    ) -> Result<(), GitCliError> {
        self.run(root, ["worktree", "add", "-b", branch, target.to_string_lossy().as_ref(), "HEAD"])
    }
    pub fn remove_worktree(&self, root: &Path, target: &Path) -> Result<(), GitCliError> {
        self.run(root, ["worktree", "remove", target.to_string_lossy().as_ref()])
    }
    fn output<const N: usize>(&self, root: &Path, args: [&str; N]) -> Result<String, GitCliError> {
        let output =
            Command::new("git").current_dir(root).args(args).output().map_err(GitCliError::Io)?;
        if !output.status.success() {
            return Err(GitCliError::Rejected);
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }
    fn run<const N: usize>(&self, root: &Path, args: [&str; N]) -> Result<(), GitCliError> {
        let output =
            Command::new("git").current_dir(root).args(args).output().map_err(GitCliError::Io)?;
        if output.status.success() {
            Ok(())
        } else {
            Err(GitCliError::Rejected)
        }
    }
}

#[derive(Debug)]
pub enum GitCliError {
    Io(std::io::Error),
    Rejected,
}
impl std::fmt::Display for GitCliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Git não está disponível ou recusou esta operação.")
    }
}
impl std::error::Error for GitCliError {}

#[cfg(test)]
mod tests {
    use std::{
        env, fs,
        process::Command,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::{GitCli, WorktreeState};

    #[test]
    fn creates_and_removes_a_clean_worktree() {
        let root = env::temp_dir().join(format!(
            "orbit-git-cli-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos()
        ));
        let worktree = root.join("isolated");
        fs::create_dir_all(&root).expect("temporary repository root");
        run(&root, ["init"]);
        run(&root, ["config", "user.email", "orbit@example.test"]);
        run(&root, ["config", "user.name", "Orbit test"]);
        run(&root, ["commit", "--allow-empty", "-m", "initial"]);

        let git = GitCli;
        assert_eq!(git.inspect(&root).expect("inspect repository").state, WorktreeState::Clean);
        git.create_worktree(&root, &worktree, "orbit/test").expect("create worktree");
        assert!(worktree.exists());
        git.remove_worktree(&root, &worktree).expect("remove clean worktree");
        assert!(!worktree.exists());

        fs::remove_dir_all(&root).expect("remove temporary repository");
    }

    fn run<const N: usize>(root: &std::path::Path, args: [&str; N]) {
        let status =
            Command::new("git").current_dir(root).args(args).status().expect("Git installed");
        assert!(status.success());
    }
}
