use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use delfos_core::{
    Branches, CommitDetail, FileDiff, Head, History, RepoWatcher, Row, Search, SwitchError, SwitchTarget,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

/// The repository of each tab (ADR 0017), by the number the UI gives the tab and sends in every command. Rows are kept
/// here and sent to the UI in windows, so a history with hundreds of thousands of commits never crosses the IPC bridge
/// at once.
#[derive(Default)]
struct AppState {
    /// `None` for a tab whose repository is being read for the first time, or could not be.
    tabs: Mutex<HashMap<u32, Option<Open>>>,
}

struct Open {
    path: String,
    history: Arc<History>,
    /// Tells the UI when the repository changes (spec 0016). `None` where the folder cannot be watched: the UI still
    /// checks when the window gets the focus.
    _watcher: Option<RepoWatcher>,
}

impl AppState {
    // A panic while holding the lock cannot leave a tab half-written (it is replaced in one
    // assignment), so a poisoned lock is still safe to use.
    fn lock(&self) -> MutexGuard<'_, HashMap<u32, Option<Open>>> {
        self.tabs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn get(&self, tab: u32) -> Option<(String, Arc<History>)> {
        let tabs = self.lock();
        let open = tabs.get(&tab)?.as_ref()?;
        Some((open.path.clone(), Arc::clone(&open.history)))
    }

    /// Makes room for the repository a tab is about to read. Closing the tab takes it away.
    fn reserve(&self, tab: u32) {
        self.lock().entry(tab).or_default();
    }

    /// Puts a repository in its tab, in place of the one before, whose watcher stops. If the tab was closed while the
    /// repository was read, it is dropped.
    fn set(&self, tab: u32, open: Open) {
        // Freeing a long history takes a while: it waits until the lock is free for the other tabs.
        let _old = match self.lock().get_mut(&tab) {
            Some(place) => place.replace(open),
            None => Some(open),
        };
    }

    /// A newer history of the repository of a tab, which keeps its watcher. False if the tab was closed meanwhile.
    fn update(&self, tab: u32, history: History) -> bool {
        let _old = match self.lock().get_mut(&tab) {
            Some(Some(open)) => std::mem::replace(&mut open.history, Arc::new(history)),
            _ => return false,
        };
        true
    }

    fn close(&self, tab: u32) {
        let _closed = self.lock().remove(&tab);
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
    /// The tab has no repository open.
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

/// The repository of a tab, or the error to give back when it has none.
fn opened(state: &AppState, tab: u32) -> Result<(String, Arc<History>), CommandError> {
    state.get(tab).ok_or(CommandError::App(AppError::NoRepository))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RepoSummary {
    path: String,
    name: String,
    total_rows: usize,
    /// The rows that are commits, not stashes.
    commits: usize,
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
        commits: history.commits,
        max_lanes: history.max_lanes,
        head_row: history
            .head
            .as_ref()
            .and_then(|h| history.place_of(&h.target))
            .map(|p| p.row),
        head: history.head.clone(),
    }
}

/// Opens a repository in a tab and watches it: each change reaches the UI as the `repo-changed` event, which only says
/// the tab, and the UI calls `refresh` (ADR 0016).
#[tauri::command]
async fn open_repo(
    tab: u32,
    path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RepoSummary, CommandError> {
    state.reserve(tab);
    let load_path = path.clone();
    let (history, watcher) = tauri::async_runtime::spawn_blocking(move || {
        // Watching starts before reading, so a change made while the history is read is told too.
        let watcher = delfos_core::watch(&load_path, move || {
            let _ = app.emit("repo-changed", tab);
        })
        .inspect_err(|e| eprintln!("{e}"))
        .ok();
        delfos_core::load(&load_path).map(|history| (history, watcher))
    })
    .await??;

    let summary = summary(&path, &history);
    state.set(
        tab,
        Open {
            path,
            history: Arc::new(history),
            _watcher: watcher,
        },
    );
    Ok(summary)
}

/// Forgets the repository of a closed tab, whose watcher stops. Not on the main thread, where freeing a long history
/// would freeze the window.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn close_repo(tab: u32, state: State<'_, AppState>) {
    state.close(tab);
}

/// Reads the repository of a tab again if its references changed since it was read (spec 0016). `None` when they did
/// not, or when the tab was closed meanwhile.
#[tauri::command]
async fn refresh(tab: u32, state: State<'_, AppState>) -> Result<Option<RepoSummary>, CommandError> {
    let (path, shown) = opened(&state, tab)?;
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
    Ok(state.update(tab, fresh).then_some(summary))
}

/// Row of a commit of the repository of a tab, by full id, to keep it selected or in view across a reload.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn row_of(tab: u32, id: String, state: State<'_, AppState>) -> Option<usize> {
    state
        .get(tab)
        .and_then(|(_, history)| history.place_of(&id))
        .map(|p| p.row)
}

#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn get_rows(tab: u32, start: usize, count: usize, state: State<'_, AppState>) -> Vec<Row> {
    let Some((_, history)) = state.get(tab) else {
        return Vec::new();
    };
    let start = start.min(history.rows.len());
    let end = start.saturating_add(count).min(history.rows.len());
    history.rows[start..end].to_vec()
}

#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn get_branches(tab: u32, state: State<'_, AppState>) -> Branches {
    state
        .get(tab)
        .map_or_else(Branches::default, |(_, h)| h.branches.clone())
}

/// Full details of one commit, for the detail panel.
#[tauri::command]
async fn get_commit(tab: u32, id: String, state: State<'_, AppState>) -> Result<CommitDetail, CommandError> {
    let (path, history) = opened(&state, tab)?;
    Ok(tauri::async_runtime::spawn_blocking(move || delfos_core::commit_detail(&path, &id, &history)).await??)
}

/// The diff of one file of a commit against its first parent (ADR 0013). `from` is where a renamed file came from.
#[tauri::command]
async fn get_diff(
    tab: u32,
    id: String,
    path: String,
    from: Option<String>,
    state: State<'_, AppState>,
) -> Result<FileDiff, CommandError> {
    let (repo, _) = opened(&state, tab)?;
    Ok(
        tauri::async_runtime::spawn_blocking(move || delfos_core::file_diff(&repo, &id, &path, from.as_deref()))
            .await??,
    )
}

/// Searches the repository of a tab by message, author or SHA (ADR 0014): how many commits match, and the first one from
/// row `start` on, downwards or upwards when `forward` is false.
#[tauri::command]
async fn search(
    tab: u32,
    query: String,
    start: usize,
    forward: bool,
    state: State<'_, AppState>,
) -> Result<Search, CommandError> {
    let (_, history) = opened(&state, tab)?;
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

/// Switches the repository of a tab to a branch or a tag. The UI reloads the repository afterwards.
#[tauri::command]
async fn switch_branch(
    tab: u32,
    kind: TargetKind,
    name: String,
    state: State<'_, AppState>,
) -> Result<SwitchResult, CommandError> {
    let (path, _) = opened(&state, tab)?;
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
    path_argument(std::env::args(), &std::env::current_dir().unwrap_or_default())
}

/// The path in the arguments of a launch made from the folder `cwd`, in full: the tabs are remembered, and what a
/// relative path names depends on where Delfos is launched from.
fn path_argument(args: impl IntoIterator<Item = String>, cwd: &Path) -> Option<String> {
    let path = cwd.join(args.into_iter().nth(1)?);
    let full = std::path::absolute(&path).unwrap_or(path);
    Some(full.to_string_lossy().into_owned())
}

/// Starts the application.
///
/// # Panics
///
/// If the window or the webview cannot be created (for example, when `WebView2` is missing).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    // Only one Delfos (ADR 0017): launching it again brings its window to the front, and the path goes to the UI. The
    // development build has the same identifier, so with this it would not start while the installed one is open.
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            if let Some(path) = path_argument(args, Path::new(&cwd)) {
                let _ = app.emit("open-path", path);
            }
        }));
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        // The installer opens Delfos again (`/R`, in tauri.conf.json: the plugin drops `installer_arg` when there is no
        // `windows` section there) without the path it was launched with: the tabs come back by themselves, and the path
        // could be relative or of another tab. That is why the UI installs with `restartAfterInstall: false`; `true`
        // would repeat the arguments.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            open_repo,
            close_repo,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn open(path: &str) -> Open {
        Open {
            path: path.to_owned(),
            history: Arc::new(History::build(Vec::new(), Vec::new(), None)),
            _watcher: None,
        }
    }

    #[test]
    fn each_tab_has_its_own_repository() {
        let state = AppState::default();
        for (tab, path) in [(1, "a"), (2, "b")] {
            state.reserve(tab);
            state.set(tab, open(path));
        }
        state.close(1);
        assert!(state.get(1).is_none());
        assert_eq!(state.get(2).map(|(path, _)| path).as_deref(), Some("b"));
    }

    #[test]
    fn a_reading_that_ends_after_its_tab_was_closed_is_dropped() {
        let state = AppState::default();
        state.reserve(1);
        state.close(1);
        state.set(1, open("a"));
        assert!(state.get(1).is_none());
        assert!(!state.update(1, History::build(Vec::new(), Vec::new(), None)));
        assert!(state.lock().is_empty());
    }

    #[test]
    fn a_relative_path_is_taken_from_the_folder_of_the_launch() {
        let cwd = std::env::temp_dir();
        let args = |path: &str| vec!["delfos".to_owned(), path.to_owned()];
        let repo = cwd.join("repo").to_string_lossy().into_owned();
        assert_eq!(path_argument(args("repo"), &cwd).as_ref(), Some(&repo));
        // A full path does not depend on it.
        assert_eq!(path_argument(args(&repo), Path::new("elsewhere")).as_ref(), Some(&repo));
        assert_eq!(path_argument(vec!["delfos".to_owned()], &cwd), None);
    }
}
