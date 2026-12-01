//! Switching branches: the only operation of Delfos that writes to a repository (ADR 0011).
//!
//! Reading uses gitoxide, but the switch itself runs `git switch`: it updates the working tree,
//! respects hooks, sparse checkouts and LFS, and refuses to overwrite local changes. Delfos never
//! passes `--force`, `--discard-changes` or `--merge`.

use std::path::Path;

use crate::paths::normalize;
use std::process::Command;

use gix::refs::Category;

/// What to switch to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchTarget<'a> {
    /// A local branch, by short name (`feature/login`).
    Local(&'a str),
    /// A remote-tracking branch, by short name (`origin/feature/login`). Switches to the local branch
    /// with the same name if there is one, otherwise creates it tracking the remote one.
    Remote(&'a str),
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SwitchError {
    #[error("no se encontró un repositorio git en esa ruta: {0}")]
    Discover(String),
    #[error("el repositorio no tiene directorio de trabajo (es bare)")]
    Bare,
    #[error("la rama {0} no existe")]
    NotFound(String),
    #[error("la rama {branch} está abierta en otro worktree: {path}")]
    InOtherWorktree { branch: String, path: String },
    #[error("tienes cambios sin guardar que se perderían al cambiar de rama: {}", .0.join(", "))]
    LocalChanges(Vec<String>),
    #[error("no se encontró git; hace falta tenerlo instalado para cambiar de rama")]
    GitNotFound,
    #[error("git no pudo cambiar de rama: {0}")]
    Git(String),
}

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Switched {
    /// Local branch checked out now.
    pub branch: String,
    /// A new local branch was created to track the remote one.
    pub created: bool,
}

/// Switches the worktree containing `path` to `target`.
///
/// # Errors
///
/// If the branch does not exist, is checked out in another worktree, local changes would be
/// overwritten, or `git` is missing or fails.
pub fn switch_branch(path: impl AsRef<Path>, target: SwitchTarget<'_>) -> Result<Switched, SwitchError> {
    let repo = gix::discover(path.as_ref()).map_err(|e| SwitchError::Discover(e.to_string()))?;
    let workdir = repo.workdir().ok_or(SwitchError::Bare)?.to_path_buf();

    let (locals, remotes) = branch_names(&repo);
    let (branch, create_from) = match target {
        SwitchTarget::Local(name) => {
            if !locals.iter().any(|l| l == name) {
                return Err(SwitchError::NotFound(name.to_owned()));
            }
            (name.to_owned(), None)
        }
        SwitchTarget::Remote(name) => {
            let Some(short) = remotes
                .iter()
                .find(|(full, _)| full == name)
                .map(|(_, short)| short.clone())
            else {
                return Err(SwitchError::NotFound(name.to_owned()));
            };
            if locals.contains(&short) {
                (short, None)
            } else {
                (short, Some(name.to_owned()))
            }
        }
    };

    if create_from.is_none()
        && let Some(path) = checked_out_elsewhere(&repo, &workdir, &branch)
    {
        return Err(SwitchError::InOtherWorktree { branch, path });
    }

    let mut args = vec!["switch".to_owned()];
    match &create_from {
        Some(remote) => args.extend([
            "--create".to_owned(),
            branch.clone(),
            "--track".to_owned(),
            remote.clone(),
        ]),
        None => args.push(branch.clone()),
    }
    run_git(&workdir, &args)?;
    Ok(Switched {
        branch,
        created: create_from.is_some(),
    })
}

/// Local branch names and (remote-tracking full short name, name without the remote).
fn branch_names(repo: &gix::Repository) -> (Vec<String>, Vec<(String, String)>) {
    let remote_names: Vec<String> = repo.remote_names().iter().map(ToString::to_string).collect();
    let mut locals = Vec::new();
    let mut remotes = Vec::new();
    let Ok(platform) = repo.references() else {
        return (locals, remotes);
    };
    let Ok(iter) = platform.all() else {
        return (locals, remotes);
    };
    for reference in iter.flatten() {
        match reference.name().category_and_short_name() {
            Some((Category::LocalBranch, short)) => locals.push(short.to_string()),
            Some((Category::RemoteBranch, short)) => {
                let full = short.to_string();
                if full.ends_with("/HEAD") {
                    continue;
                }
                let short = remote_names
                    .iter()
                    .filter(|r| {
                        full.len() > r.len() + 1 && full.starts_with(r.as_str()) && full.as_bytes()[r.len()] == b'/'
                    })
                    .max_by_key(|r| r.len())
                    .map_or_else(
                        || full.split_once('/').map_or(full.clone(), |(_, rest)| rest.to_owned()),
                        |r| full[r.len() + 1..].to_owned(),
                    );
                remotes.push((full, short));
            }
            _ => {}
        }
    }
    (locals, remotes)
}

/// Path of another worktree where `branch` is checked out, if any.
fn checked_out_elsewhere(repo: &gix::Repository, workdir: &Path, branch: &str) -> Option<String> {
    let here = normalize(workdir);
    repo.worktrees_including_main().ok()?.flatten().find_map(|wt| {
        let dir = normalize(wt.workdir()?);
        let head = wt.head_name().ok().flatten()?;
        (dir != here && head.as_ref().shorten() == branch).then(|| dir.display().to_string())
    })
}

fn run_git(workdir: &Path, args: &[String]) -> Result<(), SwitchError> {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(workdir)
        .args(args)
        // English messages so errors can be recognized, and never wait for a prompt.
        .env("LC_ALL", "C")
        .env("LANGUAGE", "C")
        .env("GIT_TERMINAL_PROMPT", "0");
    #[cfg(windows)]
    {
        // Do not flash a console window from the GUI app.
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let output = command.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => SwitchError::GitNotFound,
        _ => SwitchError::Git(e.to_string()),
    })?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let files = overwritten_files(&stderr);
    if files.is_empty() {
        Err(SwitchError::Git(stderr.trim().to_owned()))
    } else {
        Err(SwitchError::LocalChanges(files))
    }
}

/// Files listed by git when a switch would overwrite local changes (tracked or untracked).
fn overwritten_files(stderr: &str) -> Vec<String> {
    let mut files = Vec::new();
    let mut listing = false;
    for line in stderr.lines() {
        if line.contains("would be overwritten by checkout") || line.contains("would be removed by checkout") {
            listing = true;
        } else if listing && line.starts_with('\t') {
            files.push(line.trim().to_owned());
        } else {
            listing = false;
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_the_files_git_would_overwrite() {
        let stderr = "error: Your local changes to the following files would be overwritten by checkout:\n\
                      \tsrc/a.rs\n\tREADME.md\n\
                      Please commit your changes or stash them before you switch branches.\n\
                      error: The following untracked working tree files would be overwritten by checkout:\n\
                      \tnotes.txt\n\
                      Please move or remove them before you switch branches.\nAborting\n";
        assert_eq!(overwritten_files(stderr), ["src/a.rs", "README.md", "notes.txt"]);
    }

    #[test]
    fn other_errors_list_no_files() {
        assert_eq!(
            overwritten_files(
                "fatal: invalid reference: nope
"
            ),
            Vec::<String>::new()
        );
    }
}
