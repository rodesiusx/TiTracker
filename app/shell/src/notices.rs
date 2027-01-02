//! Notifications on Windows. Windows itself keeps the plan, so they come while the app is closed too,
//! but not when the computer is off at that time. Android has its own, in Notices.kt.
use serde::Deserialize;

#[derive(Deserialize)]
#[cfg_attr(not(windows), allow(dead_code))]
struct Notice {
    open: String,
    /// Milliseconds since 1970.
    at: f64,
    title: String,
    text: String,
}
#[derive(Deserialize)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Plan {
    list: Vec<Notice>,
}

/// Puts a new plan in the place of the old one.
#[cfg(not(windows))]
pub fn set(_app: &str, _plan: &Plan) -> Result<(), String> {
    Ok(())
}
#[cfg(windows)]
pub fn set(app: &str, plan: &Plan) -> Result<(), String> {
    use windows::{Data::Xml::Dom::XmlDocument, Foundation::DateTime, UI::Notifications::{ScheduledToastNotification, ToastNotificationManager}, core::HSTRING};
    let set = || -> windows::core::Result<()> {
        let app = HSTRING::from(app);
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&app)?;
        for old in notifier.GetScheduledToastNotifications()? {
            notifier.RemoveFromSchedule(&old)?;
        }
        // The open app shows these itself.
        let _ = ToastNotificationManager::History().and_then(|h| h.ClearWithId(&app));
        for n in &plan.list {
            let page = XmlDocument::new()?;
            page.LoadXml(&HSTRING::from(format!(
                r#"<toast activationType="protocol" launch="{LINK}{}"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual></toast>"#,
                plain(&n.open), plain(&n.title), plain(&n.text)
            )))?;
            // Windows counts from 1601, in tenths of a microsecond.
            let at = DateTime { UniversalTime: (n.at as i64 + 11_644_473_600_000) * 10_000 };
            // One that is just past is refused. The others still count.
            let _ = ScheduledToastNotification::CreateScheduledToastNotification(&page, at).and_then(|t| notifier.AddToSchedule(&t));
        }
        Ok(())
    };
    set().map_err(|e| e.to_string())
}
#[cfg(windows)]
fn plain(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// How a notification opens the app. The installer tells Windows about it.
#[cfg(windows)]
const LINK: &str = "ttracker:";

/// Keeps the item of the notification that opened the app, for the page. When the app is already open,
/// shows its window and says true: two of them on one file is one too many.
#[cfg(windows)]
pub fn already_open(app: &str) -> bool {
    use windows::{Win32::{Foundation::{ERROR_ALREADY_EXISTS, GetLastError}, System::Threading::CreateMutexW, UI::WindowsAndMessaging::{FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow}}, core::{HSTRING, w}};
    let item = std::env::args().nth(1).and_then(|a| a.strip_prefix(LINK).map(|x| x.trim_end_matches('/').to_string()));
    if let (Some(item), Some(folder)) = (item, std::env::var_os("APPDATA")) {
        let _ = std::fs::write(std::path::Path::new(&folder).join(app).join(OPENED), item);
    }
    // SAFETY: plain calls with texts that live longer than the calls. Windows frees the mutex when the app ends.
    unsafe {
        let mine = CreateMutexW(None, false, &HSTRING::from(app));
        if mine.is_err() || GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        if let Ok(window) = FindWindowW(w!("Window Class"), w!("T tracker")) {
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let _ = SetForegroundWindow(window);
        }
        true
    }
}

/// The file with the item to open, next to the data.
pub const OPENED: &str = "opened.txt";
