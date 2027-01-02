//! What the app asks of the device: the day, a new id, and the file where everything is kept.
use leptos::prelude::*;
use money::Day;
use money::saved::{Row, Saved, changes};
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

/// Gives the colours of the page to the bars of the phone. Only the Android app has them.
pub fn paint(dark: bool) {
    let paint = || {
        let bars = js_sys::Reflect::get(&window(), &"Bars".into()).ok().filter(|b| !b.is_undefined())?;
        // Always "rgb(1, 2, 3)", however the color is written. Android wants "#010203".
        let color = |class: &str| {
            let text = window().get_computed_style(&document().query_selector(class).ok()??).ok()??.get_property_value("background-color").ok()?;
            let parts: Vec<u8> = text.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
            let [r, g, b] = parts[..] else { return None };
            Some(format!("#{r:02x}{g:02x}{b:02x}"))
        };
        let paint: js_sys::Function = js_sys::Reflect::get(&bars, &"paint".into()).ok()?.dyn_into().ok()?;
        let top = color(".app")?;
        // Under a floating menu is the page, and the first page has no menu.
        let bottom = color(".menu-bar .nav").unwrap_or_else(|| top.clone());
        paint.call3(&bars, &top.into(), &bottom.into(), &dark.into()).ok()
    };
    let _ = paint();
}
