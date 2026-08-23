use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, ChildStdout, Command, Stdio},
};

use super::codex_worker_events::JsonlWorkerProcess;

/// A single, read-only analysis job supported by the Codex adapter.
///
/// This is deliberately not a generic process specification. The gateway owns
/// the executable, the fixed arguments, and the child-process lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexWorkerRequest {
    working_directory: PathBuf,
    prompt: String,
}

impl CodexWorkerRequest {
    pub fn new(
        working_directory: impl Into<PathBuf>,
        prompt: impl Into<String>,
    ) -> Result<Self, CodexWorkerProcessError> {
        let prompt = prompt.into();

        if prompt.trim().is_empty() {
            return Err(CodexWorkerProcessError::EmptyPrompt);
        }

        if prompt.len() > 20_000 {
            return Err(CodexWorkerProcessError::PromptTooLong);
        }

        Ok(Self { working_directory: working_directory.into(), prompt })
    }
}

/// A running Codex child process. Dropping it cleans up a still-running child.
pub struct CodexWorkerProcess {
    child: Child,
    stdout: BufReader<ChildStdout>,
}

impl CodexWorkerProcess {
    /// Requests termination and waits for the operating system to reap the child.
    pub fn terminate(&mut self) -> Result<(), CodexWorkerProcessError> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
            self.child.wait()?;
        }

        Ok(())
    }
}

impl Drop for CodexWorkerProcess {
    fn drop(&mut self) {
        let _ = self.terminate();
    }
}

impl JsonlWorkerProcess for CodexWorkerProcess {
    fn read_jsonl_line(&mut self, buffer: &mut String) -> io::Result<usize> {
        self.stdout.read_line(buffer)
    }

    fn terminate(&mut self) -> io::Result<()> {
        CodexWorkerProcess::terminate(self).map_err(|error| match error {
            CodexWorkerProcessError::Io(error) => error,
            _ => io::Error::other("Não foi possível interromper o worker Codex."),
        })
    }
}

/// Infrastructure adapter for the fixed `codex exec --json` worker mode.
pub struct CodexWorkerProcessGateway {
    executable: OsString,
    allowed_workspace_root: PathBuf,
}

impl CodexWorkerProcessGateway {
    /// Creates a gateway whose jobs may run only inside the configured project root.
    pub fn new(
        executable: impl Into<OsString>,
        allowed_workspace_root: impl Into<PathBuf>,
    ) -> Result<Self, CodexWorkerProcessError> {
        let allowed_workspace_root = canonical_directory(allowed_workspace_root.into())?;

        Ok(Self { executable: executable.into(), allowed_workspace_root })
    }

    /// Starts the fixed read-only JSONL worker. No caller-supplied program,
    /// arguments, environment, or sandbox level can reach this method.
    pub fn start_read_only(
        &self,
        request: CodexWorkerRequest,
    ) -> Result<CodexWorkerProcess, CodexWorkerProcessError> {
        let working_directory = self.authorize_working_directory(&request.working_directory)?;
        let mut command = Command::new(&self.executable);

        command
            .current_dir(working_directory)
            .args(["exec", "--json", "--ephemeral", "--sandbox", "read-only"])
            .arg(request.prompt)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env_clear()
            .envs(minimal_environment());

        let mut child = command.spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| {
            CodexWorkerProcessError::Io(io::Error::other("O stdout do worker não foi capturado."))
        })?;

        Ok(CodexWorkerProcess { child, stdout: BufReader::new(stdout) })
    }

    fn authorize_working_directory(
        &self,
        candidate: &Path,
    ) -> Result<PathBuf, CodexWorkerProcessError> {
        let candidate = canonical_directory(candidate.to_path_buf())?;

        if candidate.starts_with(&self.allowed_workspace_root) {
            Ok(candidate)
        } else {
            Err(CodexWorkerProcessError::WorkingDirectoryNotAllowed)
        }
    }
}

fn canonical_directory(path: PathBuf) -> Result<PathBuf, CodexWorkerProcessError> {
    let path = path.canonicalize()?;

    if path.is_dir() {
        Ok(path)
    } else {
        Err(CodexWorkerProcessError::WorkingDirectoryNotAllowed)
    }
}

fn minimal_environment() -> BTreeMap<OsString, OsString> {
    let mut environment = BTreeMap::new();

    copy_environment_variable("PATH", &mut environment);

    #[cfg(windows)]
    {
        copy_environment_variable("SYSTEMROOT", &mut environment);
        copy_environment_variable("WINDIR", &mut environment);
        copy_environment_variable("USERPROFILE", &mut environment);
    }

    #[cfg(not(windows))]
    copy_environment_variable("HOME", &mut environment);

    environment
}

fn copy_environment_variable(name: &str, target: &mut BTreeMap<OsString, OsString>) {
    if let Some(value) = env::var_os(name) {
        target.insert(OsString::from(name), value);
    }
}

#[derive(Debug)]
pub enum CodexWorkerProcessError {
    EmptyPrompt,
    PromptTooLong,
    WorkingDirectoryNotAllowed,
    Io(io::Error),
}

impl From<io::Error> for CodexWorkerProcessError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl std::fmt::Display for CodexWorkerProcessError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPrompt => formatter.write_str("O pedido para o worker não pode ser vazio."),
            Self::PromptTooLong => {
                formatter.write_str("O pedido para o worker excede o limite permitido.")
            }
            Self::WorkingDirectoryNotAllowed => {
                formatter.write_str("O diretório solicitado não é permitido.")
            }
            Self::Io(_) => {
                formatter.write_str("Não foi possível iniciar ou encerrar o worker Codex.")
            }
        }
    }
}

impl std::error::Error for CodexWorkerProcessError {}

#[cfg(test)]
mod tests {
    use super::{CodexWorkerProcessError, CodexWorkerProcessGateway, CodexWorkerRequest};
    use std::{env, fs};

    #[test]
    fn rejects_empty_worker_prompts() {
        let result = CodexWorkerRequest::new(".", "   ");

        assert!(matches!(result, Err(CodexWorkerProcessError::EmptyPrompt)));
    }

    #[test]
    fn rejects_working_directories_outside_the_allowed_root() {
        let workspace_root = env::temp_dir().join("orbit-worker-process-root");
        let outside_directory = env::temp_dir().join("orbit-worker-process-outside");
        fs::create_dir_all(&workspace_root).expect("test workspace root should be created");
        fs::create_dir_all(&outside_directory).expect("outside test directory should be created");

        let gateway = CodexWorkerProcessGateway::new("codex", &workspace_root)
            .expect("gateway should accept an existing workspace root");
        let request = CodexWorkerRequest::new(&outside_directory, "analyze only")
            .expect("request should be valid");

        let result = gateway.start_read_only(request);

        assert!(matches!(result, Err(CodexWorkerProcessError::WorkingDirectoryNotAllowed)));
        fs::remove_dir_all(workspace_root).expect("test workspace root should be removed");
        fs::remove_dir_all(outside_directory).expect("outside test directory should be removed");
    }
}
