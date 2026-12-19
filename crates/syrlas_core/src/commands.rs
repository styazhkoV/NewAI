use crate::error::CoreError;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use tokio::process::Command;

#[derive(Clone)]
pub struct CommandRunner {
    workspace: PathBuf,
    allowlist: HashSet<String>,
}

impl CommandRunner {
    pub fn new(workspace: impl AsRef<Path>, allowlist: &[String]) -> Result<Self, CoreError> {
        let workspace = workspace.as_ref().canonicalize()?;
        Ok(Self {
            workspace,
            allowlist: allowlist.iter().cloned().collect(),
        })
    }

    pub fn validate(
        &self,
        command: &str,
        arguments: &[String],
        working_directory: &str,
    ) -> Result<(PathBuf, Vec<String>), CoreError> {
        if !self.allowlist.contains(command) {
            return Err(CoreError::CommandNotAllowed(command.to_string()));
        }

        for argument in arguments {
            let path = Path::new(argument);
            if path.is_absolute()
                || path
                    .components()
                    .any(|component| matches!(component, Component::ParentDir))
            {
                return Err(CoreError::PathTraversal(argument.clone()));
            }
        }

        let supplied = Path::new(working_directory);
        let candidate = if supplied.is_absolute() {
            supplied.to_path_buf()
        } else {
            self.workspace.join(supplied)
        };
        let canonical = candidate.canonicalize().map_err(|_| {
            CoreError::WorkingDirectoryOutsideWorkspace(working_directory.to_string())
        })?;
        if !canonical.starts_with(&self.workspace) {
            return Err(CoreError::WorkingDirectoryOutsideWorkspace(
                working_directory.to_string(),
            ));
        }
        Ok((canonical, arguments.to_vec()))
    }

    pub async fn run(
        &self,
        command: &str,
        arguments: &[String],
        working_directory: &str,
    ) -> Result<crate::CommandOutput, CoreError> {
        let (cwd, arguments) = self.validate(command, arguments, working_directory)?;
        let output = Command::new(command)
            .args(arguments)
            .current_dir(cwd)
            .output()
            .await?;
        Ok(crate::CommandOutput {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}
