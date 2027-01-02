mod app;
mod device;
mod pages;
mod parts;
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
    // The day changes at midnight, and may have changed while the app was away.
    let _ = window_event_listener(ev::focus, move |_| app.came_back());
    let _ = window_event_listener(ev::visibilitychange, move |_| app.came_back());
    let _ = window_event_listener(ev::resize, move |_| app.measure());
    set_interval(move || { app.came_back(); app.measure() }, std::time::Duration::from_secs(10));

    let _ = window_event_listener(ev::hashchange, move |_| {
        app.page.set(Page::parse(&window().location().hash().unwrap_or_default()));
        if let Ok(Some(main)) = document().query_selector("main") {
            main.set_scroll_top(0);
        }
    });
    let _ = window_event_listener(ev::popstate, move |_| app.sheet.set(None));
    let _ = window_event_listener(ev::keydown, move |e| {
        if app.agreed.get_untracked().is_none() || app.sheet.with_untracked(Option::is_some) || app::is_typing(&e) || e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        if matches!(e.key().as_str(), "n" | "N") {
            app.open(Sheet::Entry(Draft::default()));
            e.prevent_default();
        }
    });
    Effect::new(move |_| {
        app.class();
        app.agreed.track();
        request_animation_frame(move || device::paint(app.is_dark()));
    });
    let lang = move || words::LANGS[app.words.get().0].0;

    view! {
        <div class=move || app.class() lang=lang dir=move || if lang() == "ar" { "rtl" } else { "ltr" }>
            {move || {
                app.words.track();
                match app.agreed.get() {
                    None => view! { <pages::Agreement/> }.into_any(),
                    Some(_) => view! {
                        <div class="shell"><pages::Nav/><main><pages::Top/>{move || pages::page(app.page.get())}</main></div>
                        <sheets::Host/>
                        <pages::ToastLine/>
                    }.into_any(),
                }
            }}
        </div>
    }
}
