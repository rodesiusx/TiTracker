//! What the app asks of the device: the day, a new id, and the file where everything is kept.
use leptos::prelude::*;
use money::Day;
use money::saved::{Row, Saved, changes};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

/// True in the app. False in the preview, where nothing is kept.
pub fn is_app() -> bool {
    js_sys::Reflect::has(&window(), &"__TAURI__".into()).unwrap_or(false)
}

/// The calendar day here and now, in the time zone of the device.
pub fn today() -> Day {
    let d = js_sys::Date::new_0();
    Day::new(d.get_full_year() as i32, d.get_month() + 1, d.get_date())
}

pub fn new_id() -> String {
    let mut bytes = [0u8; 16];
    if let Ok(c) = window().crypto() {
        let _ = c.get_random_values_with_u8_array(&mut bytes);
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn text(e: JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

pub async fn load() -> Result<(Vec<Row>, Saved), String> {
    let json = invoke("load", JsValue::UNDEFINED).await.map_err(text)?;
    let rows: Vec<Row> = serde_json::from_str(&json.as_string().unwrap_or_default()).map_err(|e| e.to_string())?;
    Ok((rows.clone(), Saved::from_rows(rows)?))
}

/// Writes what changed between the two.
pub async fn save(before: &[Row], after: &[Row]) -> Result<(), String> {
    let rows = changes(before, after);
    if rows.is_empty() {
        return Ok(());
    }
    let args = js_sys::Object::new();
    let json = serde_json::to_string(&rows).map_err(|e| e.to_string())?;
    js_sys::Reflect::set(&args, &"rows".into(), &json.into()).map_err(text)?;
    invoke("save", args.into()).await.map(|_| ()).map_err(text)
}

// ---- notifications ----

/// The hour they come.
const HOUR: u32 = 9;

#[derive(Clone, PartialEq, Serialize)]
pub struct Notice {
    /// The planned item that a touch opens.
    open: String,
    day: String,
    /// After this day it has nothing more to say.
    last: String,
    /// The same moment for Windows, in milliseconds.
    at: f64,
    title: String,
    text: String,
}
impl Notice {
    pub fn new(n: &money::Notice, (title, text): (String, String)) -> Notice {
        let (y, m, d) = n.on.ymd();
        let at = js_sys::Date::new_with_year_month_day_hr(y as u32, m as i32 - 1, d as i32, HOUR as i32).get_time();
        let last = if n.early { n.item.due.add(-1) } else { n.item.due.add(3650) };
        Notice { open: n.item.id.clone(), day: n.on.to_string(), last: last.to_string(), at, title, text }
    }
}
/// All that is still to come. It takes the place of the plan before it.
#[derive(Clone, PartialEq, Serialize)]
pub struct Plan {
    name: &'static str,
    hour: u32,
    list: Vec<Notice>,
}
impl Plan {
    pub fn new(name: &'static str, mut list: Vec<Notice>) -> Plan {
        let now = js_sys::Date::now();
        list.retain(|n| n.at > now);
        Plan { name, hour: HOUR, list }
    }
}

/// Calls a door of the Android app. `None` where there is none.
fn phone(name: &str, args: &js_sys::Array) -> Option<JsValue> {
    let phone = js_sys::Reflect::get(&window(), &"Phone".into()).ok().filter(|p| !p.is_undefined())?;
    let f: js_sys::Function = js_sys::Reflect::get(&phone, &name.into()).ok()?.dyn_into().ok()?;
    f.apply(&phone, args).ok()
}
pub fn plan(plan: Plan) {
    let Ok(json) = serde_json::to_string(&plan) else { return };
    if phone("plan", &js_sys::Array::of1(&json.as_str().into())).is_some() {
        return;
    }
    leptos::task::spawn_local(async move {
        let args = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&args, &"plan".into(), &json.into());
        // The list inside the app counts. Without notifications it still works.
        let _ = invoke("plan", args.into()).await;
    });
}
/// Android asks the user first. Windows and the preview do not.
pub fn allowed() -> bool {
    phone("allowed", &js_sys::Array::new()).and_then(|v| v.as_bool()).unwrap_or(true)
}
pub fn allow() {
    phone("allow", &js_sys::Array::new());
}
/// The item of the notification that opened the app, once.
pub async fn opened() -> Option<String> {
    if !is_app() {
        return None;
    }
    let id = match phone("opened", &js_sys::Array::new()) {
        Some(id) => id,
        None => invoke("opened", JsValue::UNDEFINED).await.ok()?,
    };
    id.as_string().filter(|s| !s.is_empty())
}

/// Gives the colours of the page to the bars of the phone. Only the Android app has them.
pub fn paint(dark: bool) {
    let paint = || {
        // Always "rgb(1, 2, 3)", however the color is written. Android wants "#010203".
        let color = |class: &str| {
            let text = window().get_computed_style(&document().query_selector(class).ok()??).ok()??.get_property_value("background-color").ok()?;
            let parts: Vec<u8> = text.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
            let [r, g, b] = parts[..] else { return None };
            Some(format!("#{r:02x}{g:02x}{b:02x}"))
        };
        let top = color(".app")?;
        // Under a floating menu is the page, and the first page has no menu.
        let bottom = color(".menu-bar .nav").unwrap_or_else(|| top.clone());
        phone("paint", &js_sys::Array::of3(&top.into(), &bottom.into(), &dark.into()))
    };
    let _ = paint();
}
