//! The window, and the few doors between the screens and this device.
mod notices;

use std::sync::Mutex;
use store::Store;
use tauri::{Manager, State};

/// The open file, or why it did not open.
struct Kept(Mutex<Result<Store, String>>);

#[tauri::command]
fn load(kept: State<Kept>) -> Result<String, String> {
    let kept = kept.0.lock().map_err(|e| e.to_string())?;
    let rows = kept.as_ref().map_err(Clone::clone)?.load()?;
    serde_json::to_string(&rows).map_err(|e| e.to_string())
}

#[tauri::command]
fn save(kept: State<Kept>, rows: String) -> Result<(), String> {
    let rows: Vec<money::saved::Row> = serde_json::from_str(&rows).map_err(|e| e.to_string())?;
    let mut kept = kept.0.lock().map_err(|e| e.to_string())?;
    kept.as_mut().map_err(|e| e.clone())?.save(&rows)
}

/// The notifications still to come. Only Windows uses this door.
#[tauri::command]
fn plan(app: tauri::AppHandle, plan: String) -> Result<(), String> {
    notices::set(&app.config().identifier, &serde_json::from_str(&plan).map_err(|e| e.to_string())?)
}

/// The item of the notification that opened the app, once.
#[tauri::command]
fn opened(app: tauri::AppHandle) -> Option<String> {
    let file = app.path().app_data_dir().ok()?.join(notices::OPENED);
    let item = std::fs::read_to_string(&file).ok()?;
    std::fs::remove_file(&file).ok()?;
    Some(item)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context: tauri::Context = tauri::generate_context!();
    #[cfg(windows)]
    if notices::already_open(&context.config().identifier) {
        return;
    }
    tauri::Builder::default()
        .setup(|app| {
            let folder = app.path().app_data_dir()?;
            std::fs::create_dir_all(&folder)?;
            app.manage(Kept(Mutex::new(Store::open(&folder.join("ttracker.db")))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load, save, plan, opened])
        .run(context)
        .expect("the window could not open");
}
