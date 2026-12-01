use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use delfos_core::{Head, History, Row};
use serde::Serialize;
use tauri::State;

/// The repository currently shown. Rows are kept here and sent to the UI in windows, so a
/// history with hundreds of thousands of commits never crosses the IPC bridge at once.
#[derive(Default)]
struct AppState {
    history: Mutex<Option<Arc<History>>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RepoSummary {
    path: String,
    name: String,
    total_rows: usize,
    max_lanes: usize,
    head: Option<Head>,
}

#[tauri::command]
async fn open_repo(path: String, state: State<'_, AppState>) -> Result<RepoSummary, String> {
    let load_path = path.clone();
    let history = tauri::async_runtime::spawn_blocking(move || delfos_core::load(load_path))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;

    let name = Path::new(&path)
        .file_name()
        .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
    let summary = RepoSummary {
        name,
        total_rows: history.rows.len(),
        max_lanes: history.max_lanes,
        head: history.head.clone(),
        path,
    };
    *state.history.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(history));
    Ok(summary)
}

#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri injects `State` by value")]
fn get_rows(start: usize, count: usize, state: State<'_, AppState>) -> Vec<Row> {
    // A panic while holding the lock cannot leave the history half-written (it is replaced in one
    // assignment), so a poisoned lock is still safe to read.
    let guard = state.history.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(history) = guard.as_ref() else {
        return Vec::new();
    };
    let start = start.min(history.rows.len());
    let end = start.saturating_add(count).min(history.rows.len());
    history.rows[start..end].to_vec()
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
        .invoke_handler(tauri::generate_handler![open_repo, get_rows, initial_path])
        .run(tauri::generate_context!())
        .expect("error while running Delfos");
}
