//! The window, and the only two doors between the screens and the file on this device.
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let folder = app.path().app_data_dir()?;
            std::fs::create_dir_all(&folder)?;
            app.manage(Kept(Mutex::new(Store::open(&folder.join("ttracker.db")))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load, save])
        .run(tauri::generate_context!())
        .expect("the window could not open");
}
