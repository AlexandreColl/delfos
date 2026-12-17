use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use delfos_core::{
    Branches, CommitDetail, FileDiff, Head, History, RepoWatcher, Row, Search, SwitchError, SwitchTarget,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

/// The repository currently shown. Rows are kept here and sent to the UI in windows, so a
/// history with hundreds of thousands of commits never crosses the IPC bridge at once.
#[derive(Default)]
struct AppState {
    open: Mutex<Option<Open>>,
}

struct Open {
    path: String,
    history: Arc<History>,
    /// Tells the UI when the repository changes (spec 0016). `None` where the folder cannot be watched: the UI still
    /// checks when the window gets the focus.
    _watcher: Option<RepoWatcher>,
}

impl AppState {
    // A panic while holding the lock cannot leave the state half-written (it is replaced in one
    // assignment), so a poisoned lock is still safe to use.
    fn get(&self) -> Option<(String, Arc<History>)> {
        let guard = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        guard.as_ref().map(|o| (o.path.clone(), Arc::clone(&o.history)))
    }

    /// Opens a repository in place of the one before, whose watcher stops.
    fn set(&self, path: String, history: History, watcher: Option<RepoWatcher>) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = Some(Open {
            path,
            history: Arc::new(history),
            _watcher: watcher,
        });
    }

    /// A newer history of the repository at `path`, which keeps its watcher. False if another repository was opened
    /// meanwhile: the history is not the one the window shows.
    fn update(&self, path: &str, history: History) -> bool {
        let mut guard = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        match guard.as_mut() {
            Some(open) if open.path == path => {
                open.history = Arc::new(history);
                true
            }
            _ => false,
        }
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

fn summary(path: &str, history: &History) -> RepoSummary {
    RepoSummary {
        path: path.to_owned(),
        name: Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned()),
        total_rows: history.rows.len(),
        max_lanes: history.max_lanes,
        head_row: history
            .head
            .as_ref()
            .and_then(|h| history.place_of(&h.target))
            .map(|p| p.row),
        head: history.head.clone(),
    }
}

/// Opens a repository and watches it: each change reaches the UI as the `repo-changed` event, with no data, and the UI
/// calls `refresh` (ADR 0016).
#[tauri::command]
async fn open_repo(path: String, app: AppHandle, state: State<'_, AppState>) -> Result<RepoSummary, CommandError> {
    let load_path = path.clone();
    let (history, watcher) = tauri::async_runtime::spawn_blocking(move || {
        // Watching starts before reading, so a change made while the history is read is told too.
        let watcher = delfos_core::watch(&load_path, move || {
            let _ = app.emit("repo-changed", ());
        })
        .inspect_err(|e| eprintln!("{e}"))
        .ok();
        delfos_core::load(&load_path).map(|history| (history, watcher))
    })
    .await??;

    let summary = summary(&path, &history);
    state.set(path, history, watcher);
    Ok(summary)
}

/// Reads the open repository again if its references changed since it was read (spec 0016). `None` when they did not,
/// or when another repository was opened meanwhile.
#[tauri::command]
async fn refresh(state: State<'_, AppState>) -> Result<Option<RepoSummary>, CommandError> {
    let (path, shown) = opened(&state)?;
    let read_path = path.clone();
    let fresh = tauri::async_runtime::spawn_blocking(move || {
        if delfos_core::refs_state(&read_path)? == shown.refs {
            return Ok::<_, delfos_core::Error>(None);
        }
        delfos_core::load(&read_path).map(Some)
    })
    .await??;
    let Some(fresh) = fresh else {
        return Ok(None);
    };
    let summary = summary(&path, &fresh);
    Ok(state.update(&path, fresh).then_some(summary))
}

/// Row of a commit of the open repository, by full id, to keep it selected or in view across a reload.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn row_of(id: String, state: State<'_, AppState>) -> Option<usize> {
    state
        .get()
        .and_then(|(_, history)| history.place_of(&id))
        .map(|p| p.row)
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
            refresh,
            row_of,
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
