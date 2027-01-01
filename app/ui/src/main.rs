mod app;
mod device;
mod pages;
mod rose;
mod sample;
mod sheets;
mod words;

use app::{App, Draft, Page, Sheet};
use leptos::{ev, prelude::*};

fn main() {
    console_error_panic_hook::set_once();
    if !device::is_app() {
        return leptos::mount::mount_to_body(|| view! { <Root app=App::preview()/> });
    }
    // Leptos is not started yet, so this cannot be its own spawn_local.
    wasm_bindgen_futures::spawn_local(async {
        match device::load().await {
            Ok((rows, saved)) => leptos::mount::mount_to_body(move || view! { <Root app=App::from_file(rows, saved)/> }),
            Err(why) => leptos::mount::mount_to_body(move || view! { <pages::NotOpen why/> }),
        }
    });
}

#[component]
fn Root(app: App) -> impl IntoView {
    provide_context(app);
    rose::watch_look(app.look);
    // The day changes at midnight, and may have changed while the app was away.
    let _ = window_event_listener(ev::focus, move |_| app.check_day());
    let _ = window_event_listener(ev::visibilitychange, move |_| app.check_day());
    set_interval(move || app.check_day(), std::time::Duration::from_secs(10));

    let _ = window_event_listener(ev::hashchange, move |_| {
        app.page.set(Page::parse(&window().location().hash().unwrap_or_default()));
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let _ = window_event_listener(ev::popstate, move |_| app.sheet.set(None));
    let _ = window_event_listener(ev::keydown, move |e| {
        if app.agreed.get_untracked().is_none() || app.sheet.with_untracked(Option::is_some) || app::is_typing(&e) || e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let on_today = app.page.get_untracked() == Page::Today;
        match e.key().as_str() {
            "n" | "N" => app.open(Sheet::Entry(Draft::default())),
            "ArrowLeft" | "ArrowDown" if on_today => app.step_day(-1),
            "ArrowRight" | "ArrowUp" if on_today => app.step_day(1),
            "Home" if on_today => app.step_day(-31),
            "Escape" | "End" if on_today => app.day.set(app.today.get_untracked()),
            _ => return,
        }
        e.prevent_default();
    });

    move || match app.agreed.get() {
        None => view! { <pages::Agreement/> }.into_any(),
        Some(_) => view! {
            <pages::Nav/>
            <main>{move || pages::page(app.page.get())}</main>
            <sheets::Host/>
            <pages::ToastLine/>
        }.into_any(),
    }
}
