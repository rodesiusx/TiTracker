//! Draws the rose on a canvas, and lets a finger, a mouse or the keys choose a day on it.
use crate::app::{Sheet, app, reduced_motion};
use crate::words as w;
use leptos::html::Canvas;
use leptos::prelude::*;
use money::{Day, missing, money, rose, whole};
use wasm_bindgen::{JsCast, JsValue};

type Kept = Vec<Option<f64>>;

#[derive(Clone, Copy)]
struct Size {
    lines: usize,
    steps: usize,
    width: f64,
}
const BIG: Size = Size { lines: 46, steps: 1440, width: 0.0029 };
const SMALL: Size = Size { lines: 13, steps: 560, width: 0.011 };

fn rgb(hex: &str) -> [f64; 3] {
    [1, 3, 5].map(|i| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0) as f64)
}

/// `shown` is how much of the circle is drawn, for the opening.
fn draw(canvas: &web_sys::HtmlCanvasElement, kept: &[Option<f64>], month: u32, size: Size, shown: f64) -> Option<()> {
    let px = (canvas.client_width() as f64 * window().device_pixel_ratio()).round();
    if px < 1.0 || kept.is_empty() {
        return None;
    }
    if canvas.width() != px as u32 {
        canvas.set_width(px as u32);
        canvas.set_height(px as u32);
    }
    let c: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let css = window().get_computed_style(canvas).ok()??;
    let color = |name: &str| css.get_property_value(name).unwrap_or_default().trim().to_string();
    let stops = ["--rose1", "--rose2", "--rose3"].map(|n| rgb(&color(n)));
    let grey = color("--future");
    let r = rose(kept, month, size.lines, size.steps);
    let end = (size.steps as f64 * shown).round() as usize;
    c.set_transform(px / 2.0, 0.0, 0.0, px / 2.0, px / 2.0, px / 2.0).ok()?;
    c.clear_rect(-1.0, -1.0, 2.0, 2.0);
    c.set_line_width(size.width.max(1.1 / px));
    c.set_line_join("round");
    for line in &r.lines {
        let part = |from: usize, to: usize, color: &str| {
            let to = to.min(end);
            if from >= to {
                return;
            }
            c.begin_path();
            c.move_to(line.points[from].0, line.points[from].1);
            for p in &line.points[from + 1..=to] {
                c.line_to(p.0, p.1);
            }
            c.set_stroke_style_str(color);
            c.stroke();
        };
        part(0, r.first, &grey);
        part(r.last, size.steps, &grey);
        let (k, t) = if line.p < 0.5 { (0, line.p * 2.0) } else { (1, line.p * 2.0 - 1.0) };
        let mix = |i: usize| (stops[k][i] * (1.0 - t) + stops[k + 1][i] * t).round();
        part(r.first, r.last, &format!("rgb({},{},{})", mix(0), mix(1), mix(2)));
    }
    Some(())
}

/// A rose that is only looked at.
#[component]
pub fn RoseImage(kept: Signal<Kept>, month: u32) -> impl IntoView {
    let app = app();
    let canvas = NodeRef::<Canvas>::new();
    Effect::new(move |_| {
        app.look.track();
        let kept = kept.get();
        request_animation_frame(move || {
            if let Some(c) = canvas.get_untracked() {
                draw(&c, &kept, month, SMALL, 1.0);
            }
        });
    });
    view! { <canvas node_ref=canvas aria-hidden="true"></canvas> }
}

/// Calls `frame` with 0 to 1 until `ms` have passed. A newer animation stops this one.
fn animate(ms: f64, alive: impl Fn() -> bool + 'static, frame: impl Fn(f64) + 'static) {
    fn next(start: f64, ms: f64, alive: impl Fn() -> bool + 'static, frame: impl Fn(f64) + 'static) {
        request_animation_frame(move || {
            if !alive() {
                return;
            }
            let x = ((js_sys::Date::now() - start) / ms).min(1.0);
            frame(1.0 - (1.0 - x).powi(3));
            if x < 1.0 {
                next(start, ms, alive, frame);
            }
        });
    }
    next(js_sys::Date::now(), ms, alive, frame);
}

/// The rose of this month.
#[component]
pub fn Rose() -> impl IntoView {
    let app = app();
    let canvas = NodeRef::<Canvas>::new();
    let kept = Memo::new(move |_| app.view.with(|b| b.petals(app.today.get(), app.today.get())));
    let period = move || app.now.get().period;
    let before = StoredValue::new(None::<Kept>);
    let turn = StoredValue::new(0u32);

    Effect::new(move |_| {
        app.look.track();
        let (to, month) = (kept.get(), period().from.ymd().1);
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        let alive = move || turn.try_get_value() == Some(mine);
        let from = before.get_value().filter(|f| f.len() == to.len() && *f != to);
        let first = !app.opened.get_value();
        app.opened.set_value(true);
        before.set_value(Some(to.clone()));
        let paint = move |k: &[Option<f64>], shown: f64| {
            if let Some(c) = canvas.get_untracked() {
                draw(&c, k, month, BIG, shown);
            }
        };
        if reduced_motion() || (from.is_none() && !first) {
            request_animation_frame(move || paint(&to, 1.0));
        } else if let Some(from) = from {
            animate(400.0, alive, move |x| {
                let k: Kept = to.iter().zip(&from).map(|(b, a)| b.map(|b| { let a = a.unwrap_or(0.5); a + (b - a) * x })).collect();
                paint(&k, 1.0);
            });
        } else {
            animate(850.0, alive, move |x| paint(&to, x));
        }
    });

    // Which day is under the pointer: its angle, clockwise from the top.
    let pick = move |ev: &web_sys::PointerEvent, pressed: bool| {
        let Some(c) = canvas.get_untracked() else { return };
        let r = c.get_bounding_client_rect();
        let half = r.width() / 2.0;
        let (x, y) = (ev.client_x() as f64 - r.left() - half, ev.client_y() as f64 - r.top() - half);
        if x.hypot(y) > half * 1.02 {
            if pressed {
                app.day.set(app.today.get_untracked());
            }
            return;
        }
        let p = app.now.get_untracked().period;
        let n = (p.to.0 - p.from.0 + 1) as f64;
        let turn = x.atan2(-y).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
        let d = p.from.add((turn * n) as i32).min(app.today.get_untracked());
        if app.day.get_untracked() != d {
            app.day.set(d);
        }
    };
    let chosen = Memo::new(move |_| app.view.with(|b| b.day(app.day.get())));
    let is_today = move || app.day.get() == app.today.get();
    let text = move || {
        let v = chosen.get();
        w::rose_day(v.date, v.everyday, v.allowance)
    };
    let angle = move || {
        let p = period();
        ((app.day.get().0 - p.from.0) as f64 + 0.5) / (p.to.0 - p.from.0 + 1) as f64 * 360.0
    };
    let center = move || {
        let v = chosen.get();
        match v.danger() {
            _ if !is_today() => (money(v.everyday), w::SPENT, false),
            0 => (whole(v.left_today().max(0)), w::DIRHAMS, false),
            d => (missing(d), w::DIRHAMS, true),
        }
    };
    // A click keeps a day. The mouse alone only shows it while it is there.
    let kept_day = StoredValue::new(false);
    Effect::new(move |_| if is_today() { kept_day.set_value(false) });
    let day_number = move |d: Day| (d.0 - period().from.0 + 1).to_string();
    view! {
        <div class="rose">
            <canvas node_ref=canvas aria-hidden="true"></canvas>
            <div class="ring" role="slider" tabindex="0" aria-label=w::DAYS_OF_MONTH aria-valuemin="1"
                aria-valuemax=move || day_number(app.today.get()) aria-valuenow=move || day_number(app.day.get()) aria-valuetext=text
                on:pointerdown=move |ev| {
                    if let Some(t) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                        let _ = t.set_pointer_capture(ev.pointer_id());
                    }
                    pick(&ev, true);
                    kept_day.set_value(true);
                }
                on:pointermove=move |ev| { if ev.buttons() > 0 || (ev.pointer_type() == "mouse" && !kept_day.get_value()) { pick(&ev, false) } }
                on:pointerleave=move |ev| { if ev.pointer_type() == "mouse" && !kept_day.get_value() { app.day.set(app.today.get_untracked()) } }>
            </div>
            <i class="mark" class:off=is_today style:transform=move || format!("rotate({}deg)", angle())></i>
            <button class="center" class:over=move || center().2
                on:click=move |_| if is_today() { app.open(Sheet::Why) } else { app.day.set(app.today.get_untracked()) }>
                <strong class:long=move || { center().0.len() > 6 }>{move || center().0}</strong>
                <span>{move || center().1}</span>
            </button>
        </div>
    }
}

/// Redraw when the window changes size or the system changes between light and dark.
pub fn watch_look(look: RwSignal<u32>) {
    let _ = window_event_listener(leptos::ev::resize, move |_| look.update(|n| *n += 1));
    if let Ok(Some(m)) = window().match_media("(prefers-color-scheme: dark)") {
        let f = wasm_bindgen::closure::Closure::<dyn FnMut(JsValue)>::new(move |_| look.update(|n| *n += 1));
        let _ = m.add_event_listener_with_callback("change", f.as_ref().unchecked_ref());
        f.forget();
    }
}
