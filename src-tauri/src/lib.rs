use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use delfos_core::{Branches, CommitDetail, FileDiff, Head, History, Row, Search, SwitchError, SwitchTarget};
use serde::{Deserialize, Serialize};
use tauri::State;

/// The repository currently shown. Rows are kept here and sent to the UI in windows, so a
/// history with hundreds of thousands of commits never crosses the IPC bridge at once.
#[derive(Default)]
struct AppState {
    open: Mutex<Option<Open>>,
}

struct Open {
    path: String,
    history: Arc<History>,
}

impl AppState {
    // A panic while holding the lock cannot leave the state half-written (it is replaced in one
    // assignment), so a poisoned lock is still safe to use.
    fn get(&self) -> Option<(String, Arc<History>)> {
        let guard = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        guard.as_ref().map(|o| (o.path.clone(), Arc::clone(&o.history)))
    }

    fn set(&self, path: String, history: History) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = Some(Open {
            path,
            history: Arc::new(history),
        });
    }
}

/// What a command fails with. It crosses to the UI as `{ code, detail }`, and the UI writes it in the chosen language
/// (ADR 0015).
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum CommandError {
    Core(delfos_core::Error),
    Switch(SwitchError),
    App(AppError),
}

#[derive(Debug, Serialize)]
#[serde(tag = "code", content = "detail", rename_all = "kebab-case")]
enum AppError {
    /// No repository is open yet.
    NoRepository,
    /// The work never finished, because its thread panicked or was cancelled.
    Task(String),
}

impl From<delfos_core::Error> for CommandError {
    fn from(e: delfos_core::Error) -> Self {
        Self::Core(e)
    }
}

impl From<SwitchError> for CommandError {
    fn from(e: SwitchError) -> Self {
        Self::Switch(e)
    }
}

impl From<tauri::Error> for CommandError {
    fn from(e: tauri::Error) -> Self {
        Self::App(AppError::Task(e.to_string()))
    }
}

/// The open repository, or the error to give back when there is none.
fn opened(state: &AppState) -> Result<(String, Arc<History>), CommandError> {
    state.get().ok_or(CommandError::App(AppError::NoRepository))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RepoSummary {
    path: String,
    name: String,
    total_rows: usize,
    max_lanes: usize,
    head: Option<Head>,
    /// Row of the commit `HEAD` points at.
    head_row: Option<usize>,
}

#[tauri::command]
async fn open_repo(path: String, state: State<'_, AppState>) -> Result<RepoSummary, CommandError> {
    let load_path = path.clone();
    let history = tauri::async_runtime::spawn_blocking(move || delfos_core::load(load_path)).await??;

    let name = Path::new(&path)
        .file_name()
        .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
    let summary = RepoSummary {
        name,
        total_rows: history.rows.len(),
        max_lanes: history.max_lanes,
        head_row: history
            .head
            .as_ref()
            .and_then(|h| history.place_of(&h.target))
            .map(|p| p.row),
        head: history.head.clone(),
        path: path.clone(),
    };
    state.set(path, history);
    Ok(summary)
}

#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn get_rows(start: usize, count: usize, state: State<'_, AppState>) -> Vec<Row> {
    let Some((_, history)) = state.get() else {
        return Vec::new();
    };
    let start = start.min(history.rows.len());
    let end = start.saturating_add(count).min(history.rows.len());
    history.rows[start..end].to_vec()
}

#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn get_branches(state: State<'_, AppState>) -> Branches {
    state.get().map_or_else(Branches::default, |(_, h)| h.branches.clone())
}

/// Full details of one commit of the open repository, for the detail panel.
#[tauri::command]
async fn get_commit(id: String, state: State<'_, AppState>) -> Result<CommitDetail, CommandError> {
    let (path, history) = opened(&state)?;
    Ok(tauri::async_runtime::spawn_blocking(move || delfos_core::commit_detail(&path, &id, &history)).await??)
}

/// The diff of one file of a commit against its first parent (ADR 0013). `from` is where a renamed file came from.
#[tauri::command]
async fn get_diff(
    id: String,
    path: String,
    from: Option<String>,
    state: State<'_, AppState>,
) -> Result<FileDiff, CommandError> {
    let (repo, _) = opened(&state)?;
    Ok(
        tauri::async_runtime::spawn_blocking(move || delfos_core::file_diff(&repo, &id, &path, from.as_deref()))
            .await??,
    )
}

/// Searches the open repository by message, author or SHA (ADR 0014): how many commits match, and the first one from
/// row `start` on, downwards or upwards when `forward` is false.
#[tauri::command]
async fn search(
    query: String,
    start: usize,
    forward: bool,
    state: State<'_, AppState>,
) -> Result<Search, CommandError> {
    let (_, history) = opened(&state)?;
    Ok(tauri::async_runtime::spawn_blocking(move || history.search(&query, start, forward)).await?)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum TargetKind {
    Local,
    Remote,
    Tag,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SwitchResult {
    /// Branch checked out now, or the tag `HEAD` is detached at.
    name: String,
    created: bool,
    detached: bool,
}

/// Switches the open repository to a branch or a tag. The UI reloads the repository afterwards.
#[tauri::command]
async fn switch_branch(
    kind: TargetKind,
    name: String,
    state: State<'_, AppState>,
) -> Result<SwitchResult, CommandError> {
    let (path, _) = opened(&state)?;
    let switched = tauri::async_runtime::spawn_blocking(move || {
        let target = match kind {
            TargetKind::Local => SwitchTarget::Local(&name),
            TargetKind::Remote => SwitchTarget::Remote(&name),
            TargetKind::Tag => SwitchTarget::Tag(&name),
        };
        delfos_core::switch_branch(&path, target)
    })
    .await??;
    Ok(SwitchResult {
        name: switched.name,
        created: switched.created,
        detached: switched.detached,
    })
}

/// Repository path passed on the command line (`delfos <ruta>`), if any.
#[tauri::command]
fn initial_path() -> Option<String> {
    std::env::args().nth(1)
}

/// Starts the application.
///
/// # Panics
///
/// If the window or the webview cannot be created (for example, when `WebView2` is missing).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            open_repo,
            get_rows,
            get_branches,
            get_commit,
            get_diff,
            search,
            switch_branch,
            initial_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running Delfos");
}
