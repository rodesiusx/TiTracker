//! Small pieces that every page uses: icons, amounts, rows, cards and charts.
use crate::app::{Look, Sheet, app};
use crate::words as w;
use leptos::prelude::*;
use money::*;

pub fn icon(name: &str, class: &'static str) -> AnyView {
    let draw = match name {
        "home" => r#"<path d="M4 11l8-7 8 7v9h-5v-6H9v6H4z"/>"#,
        "all" => r#"<path d="M4 8h15l-4-4M20 16H5l4 4"/>"#,
        "bills" => r#"<path d="M4 6h16v14H4zM4 10h16M8 3v4M16 3v4M8 14h3"/>"#,
        "accounts" => r#"<path d="M4 7h16v12H4zM4 7l11-3v3M15 13h5"/>"#,
        "more" => r#"<path d="M5 5h5v5H5zM14 5h5v5h-5zM5 14h5v5H5zM14 14h5v5h-5z"/>"#,
        "settings" => r#"<path d="M10.4 5.8L10.7 3.3L13.3 3.3L13.6 5.8L15.3 6.5L17.2 4.9L19.1 6.8L17.5 8.7L18.2 10.4L20.7 10.7L20.7 13.3L18.2 13.6L17.5 15.3L19.1 17.2L17.2 19.1L15.3 17.5L13.6 18.2L13.3 20.7L10.7 20.7L10.4 18.2L8.7 17.5L6.8 19.1L4.9 17.2L6.5 15.3L5.8 13.6L3.3 13.3L3.3 10.7L5.8 10.4L6.5 8.7L4.9 6.8L6.8 4.9L8.7 6.5Z"/><circle cx="12" cy="12" r="2.8"/>"#,
        "debts" => r#"<circle cx="8" cy="8" r="3"/><circle cx="17" cy="9" r="2.5"/><path d="M3 19c0-3 2-5 5-5s5 2 5 5M15 14c3 0 5 2 5 4"/>"#,
        "saving" => r#"<path d="M5 12a7 5.5 0 0 1 12-3l3-1v4l1 1v3h-2l-2 2v2h-3v-2h-4v2H7v-3a5 5 0 0 1-2-5z"/><path d="M10 9.5h4"/>"#,
        "investing" => r#"<path d="M4 17l5-6 4 3 7-8M15 6h5v5"/>"#,
        "goals" => r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="4"/><path d="M12 12l7-7"/>"#,
        "budgets" => r#"<path d="M12 4a8 8 0 1 0 8 8h-8z"/><path d="M15 3.5A8 8 0 0 1 20.5 9H15z"/>"#,
        "end-of-month" => r#"<path d="M4 20V9M9 20v-6M14 20V7M19 20v-9" stroke-dasharray="3 2.5"/>"#,
        "reports" => r#"<path d="M6 3h9l4 4v14H6zM9 17v-4M12.5 17v-7M16 17v-2"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "back" => r#"<path d="M15 5l-7 7 7 7"/>"#,
        "next" => r#"<path d="M9 5l7 7-7 7"/>"#,
        "erase" => r#"<path d="M9 6h11v12H9l-5-6zM12 10l4 4M16 10l-4 4"/>"#,
        "bell" => r#"<path d="M6 17V11a6 6 0 0 1 12 0v6l1.5 1.5h-15zM10 21h4"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="6"/><path d="M16 16l4 4"/>"#,
        "sun" => r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M6 6l1 1M17 17l1 1M6 18l1-1M17 7l1-1"/>"#,
        "moon" => r#"<path d="M19 14.5A7.5 7.5 0 0 1 9.5 5a7.5 7.5 0 1 0 9.5 9.5z"/>"#,
        "down" => r#"<path d="M12 5v14M6 13l6 6 6-6"/>"#,
        "up" => r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#,
        "check" => r#"<path d="M5 12l5 5 9-10"/>"#,
        "food" => r#"<path d="M3 5h3l2 10h10l2-7H7"/><circle cx="10" cy="19" r="1.3"/><circle cx="16" cy="19" r="1.3"/>"#,
        "transport" => r#"<path d="M5 5h14v12H5zM5 11h14M8 17v2M16 17v2M8 14h1M15 14h1"/>"#,
        "health" => r#"<path d="M12 20S4 15 4 9.5A4 4 0 0 1 12 8a4 4 0 0 1 8 1.5C20 15 12 20 12 20z"/>"#,
        "shopping" => r#"<path d="M8 4l4 2 4-2 5 4-3 3-1-1v10H7V10l-1 1-3-3z"/>"#,
        "fun" => r#"<path d="M4 7h16v3a2 2 0 0 0 0 4v3H4v-3a2 2 0 0 0 0-4zM14 7v10"/>"#,
        "bill" => r#"<path d="M13 3L5 14h6l-1 7 8-11h-6z"/>"#,
        "income" => r#"<path d="M4 8h16v11H4zM9 8V5h6v3M4 13h16"/>"#,
        "travel" => r#"<path d="M3 13l18-7-6 14-3-6z"/>"#,
        "education" => r#"<path d="M12 7c-2-2-5-2-8-2v13c3 0 6 0 8 2 2-2 5-2 8-2V5c-3 0-6 0-8 2zM12 7v13"/>"#,
        "gifts" => r#"<path d="M5 12h14v8H5zM4 8h16v4H4zM12 8v12M12 8c-4 0-5-4-3-4s3 4 3 4 1-4 3-4 1 4-3 4z"/>"#,
        "other" => r#"<circle cx="6" cy="12" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="18" cy="12" r="1.5"/>"#,
        _ => r#"<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3"/>"#,
    };
    view! { <svg class=format!("ic {class}") viewBox="0 0 24 24" aria-hidden="true" inner_html=draw></svg> }.into_any()
}
/// A T whose foot is made of rising bars.
pub fn logo() -> AnyView {
    view! { <svg class="logo" viewBox="0 0 40 40" aria-hidden="true"><path d="M4 6h32v7H4z"/><path d="M8 27h6v8H8zM17 22h6v13h-6zM26 17h6v18h-6z"/></svg> }.into_any()
}

// ---- amounts ----

/// `sign` is "+", "-" or nothing.
pub fn signed(c: Cents, sign: &str) -> AnyView {
    view! { <span class="m"><bdi dir="ltr">{format!("{sign}{}", w::num(c))}</bdi>" "<i>{w::cur()}</i></span> }.into_any()
}
pub fn amount(c: Cents) -> AnyView {
    signed(c, "")
}
/// The main number of a card. It gets smaller when it is long.
pub fn big(c: Cents) -> AnyView {
    let n = w::num(c);
    let long = n.chars().count() as f64 + w::cur().chars().count() as f64 * 0.55 + 0.5;
    view! { <p class="fit"><strong class="big" style=("--n", format!("{long:.1}"))><bdi dir="ltr">{n}</bdi><i>{w::cur()}</i></strong></p> }.into_any()
}
/// A name, or what it means, over a big number.
pub fn sum(name: &str, c: Cents) -> AnyView {
    view! { <div class="sum"><h2>{name.to_string()}</h2>{big(c)}</div> }.into_any()
}

// ---- categories ----

/// The icon and the colour of a category.
pub fn sign_of(id: &str) -> (&'static str, String) {
    const OWN: [(&str, &str); 11] = [
        ("food", "food"), ("transport", "transport"), ("shopping", "shopping"), ("bills", "bill"), ("health", "health"), ("fun", "fun"),
        ("education", "education"), ("travel", "travel"), ("gifts", "gifts"), ("salary", "income"), ("other", "other"),
    ];
    match OWN.iter().find(|c| c.0 == id) {
        Some((id, icon)) => (icon, format!("var(--k-{id})")),
        None => {
            let n = id.bytes().fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
            ("target", format!("var(--k-{})", OWN[n % 9].0))
        }
    }
}
pub fn tile(icon_name: &str, color: String) -> AnyView {
    view! { <span class="ti" style=("--c", color)>{icon(icon_name, "")}</span> }.into_any()
}
pub fn category_tile(id: &str) -> AnyView {
    let (icon, color) = sign_of(id);
    tile(icon, color)
}
pub fn category_name(b: &Book, id: &str) -> String {
    b.categories.iter().find(|c| c.id == id).map_or(w::other().into(), |c| c.name.clone())
}

// ---- rows and cards ----

/// An icon, a name with a line under it, and an amount. With `act` the whole row is a button.
#[derive(Default)]
pub struct Row {
    pub tile: Option<AnyView>,
    pub name: String,
    pub sub: String,
    pub end: Option<AnyView>,
    pub act: Option<Callback<()>>,
}
impl Row {
    pub fn on(self, f: impl Fn() + Send + Sync + 'static) -> Row {
        Row { act: Some(Callback::new(move |()| f())), ..self }
    }
    pub fn view(self) -> AnyView {
        let inside = view! {
            {self.tile}
            <span class="what"><b><bdi>{self.name}</bdi></b>{(!self.sub.is_empty()).then(|| view! { <small>{self.sub}</small> })}</span>
            {self.end}
        };
        match self.act {
            Some(act) => view! { <li><button type="button" class="row" on:click=move |_| act.run(())>{inside}</button></li> }.into_any(),
            None => view! { <li class="row">{inside}</li> }.into_any(),
        }
    }
}
pub fn list(rows: Vec<AnyView>) -> AnyView {
    view! { <ul class="list">{rows}</ul> }.into_any()
}
pub fn card(title: &str, class: &str, side: impl IntoView + 'static, body: impl IntoView + 'static) -> AnyView {
    view! { <section class=format!("card {class}")><header><h2>{title.to_string()}</h2>{side}</header>{body}</section> }.into_any()
}
pub fn plain_card(body: impl IntoView + 'static) -> AnyView {
    view! { <section class="card">{body}</section> }.into_any()
}
pub fn see_all(path: &'static str) -> AnyView {
    view! { <a class="lk" href=format!("#/{path}")>{w::see_all()}</a> }.into_any()
}
pub fn hint(text: impl Into<String>) -> AnyView {
    view! { <p class="none">{text.into()}</p> }.into_any()
}
/// The button that adds something.
pub fn add_button(text: &'static str, s: Sheet) -> AnyView {
    let app = app();
    view! { <button type="button" class="add" on:click=move |_| app.open(s.clone())>{icon("plus", "")}<span>{text}</span></button> }.into_any()
}
/// Buttons side by side, one of them is on.
pub fn seg(label: &'static str, class: &'static str, buttons: Vec<AnyView>) -> AnyView {
    view! { <div class=format!("seg {class}") role="group" aria-label=label>{buttons}</div> }.into_any()
}
pub fn choice(text: impl Into<String>, on: impl Fn() -> bool + Send + Sync + 'static, act: impl Fn() + 'static) -> AnyView {
    view! { <button type="button" aria-pressed=move || on().to_string() on:click=move |_| act()><bdi>{text.into()}</bdi></button> }.into_any()
}
pub fn bar(part: f64, color: Option<String>) -> AnyView {
    view! { <span class="bar"><i style:width=format!("{:.1}%", part.clamp(0.0, 1.0) * 100.0) style:background=color.unwrap_or_default()></i></span> }.into_any()
}

// ---- charts ----

/// Whole percentages that add up to 100.
pub fn shares(values: &[Cents]) -> Vec<i64> {
    let all = values.iter().sum::<Cents>().max(1);
    let mut out: Vec<i64> = values.iter().map(|v| v * 100 / all).collect();
    let mut rest: Vec<usize> = (0..values.len()).collect();
    rest.sort_by_key(|i| std::cmp::Reverse(values[*i] * 100 % all));
    for i in rest.into_iter().take((100 - out.iter().sum::<i64>()).max(0) as usize) {
        out[i] += 1;
    }
    out
}

/// A part of the spending: its name, colour and amount.
#[derive(Clone)]
pub struct Part {
    pub name: String,
    pub color: String,
    pub value: Cents,
}
/// The biggest ones, and the rest together.
pub fn parts(b: &Book, categories: &[(String, Cents)], max: usize) -> Vec<Part> {
    let cut = if categories.len() > max + 1 { max } else { categories.len() };
    let (top, rest) = categories.split_at(cut);
    let mut out: Vec<_> = top.iter().map(|(id, v)| Part { name: category_name(b, id), color: sign_of(id).1, value: *v }).collect();
    let rest: Cents = rest.iter().map(|c| c.1).sum();
    if rest > 0 {
        out.push(Part { name: w::other().into(), color: "var(--k-other)".into(), value: rest });
    }
    out
}

/// A cake, or a ring in the navy look.
pub fn cake(parts: &[Part]) -> AnyView {
    let app = app();
    let parts = parts.to_vec();
    let draw = move || {
        let hole = if app.look.get() == Look::Navy { 62.0 } else { 0.0 };
        let all = parts.iter().map(|p| p.value).sum::<Cents>().max(1) as f64;
        let mut from = -std::f64::consts::FRAC_PI_2;
        parts.iter().enumerate().map(|(i, p)| {
            let angle = (p.value as f64 / all).min(0.9999) * std::f64::consts::TAU;
            let to = from + angle;
            let r = if i == 0 || hole > 0.0 { 100.0 } else { 92.0 };
            let at = |a: f64, r: f64| format!("{:.2} {:.2}", a.cos() * r, a.sin() * r);
            let big = (angle > std::f64::consts::PI) as u8;
            let path = format!("M{}A{r} {r} 0 {big} 1 {}L{}A{hole} {hole} 0 {big} 0 {}Z", at(from, r), at(to, r), at(to, hole), at(from, hole));
            from = to;
            format!(r#"<path d="{path}" fill="{}"/>"#, p.color)
        }).collect::<String>()
    };
    view! { <svg class="pie" viewBox="-102 -102 204 204" aria-hidden="true" inner_html=draw></svg> }.into_any()
}
pub fn legend(parts: &[Part], with_amounts: bool) -> AnyView {
    let pc = shares(&parts.iter().map(|p| p.value).collect::<Vec<_>>());
    let rows = parts.iter().zip(pc).map(|(p, n)| view! {
        <li><i style:background=p.color.clone()></i><span><bdi>{p.name.clone()}</bdi></span>{with_amounts.then(|| amount(p.value))}<b>{format!("{n}%")}</b></li>
    }).collect_view();
    view! { <ul class="leg">{rows}</ul> }.into_any()
}

/// One bar for each month. With `act` they are buttons.
pub struct Month {
    pub from: Day,
    pub value: Cents,
    pub on: bool,
}
pub fn bars(months: Vec<Month>, act: Option<Callback<Day>>) -> AnyView {
    let top = months.iter().map(|m| m.value).max().unwrap_or(0).max(1) as f64;
    let all = months.into_iter().map(|m| {
        let (from, on) = (m.from, if m.on { "now" } else { "" });
        let value = m.value / 100;
        let text = if value >= 100_000 { format!("{}k", value / 1000) } else { w::num(value * 100) };
        let inside = view! { <b dir="ltr">{text}</b><i style:height=format!("calc((100% - 2.9rem) * {:.3})", m.value as f64 / top)></i><span>{w::short_month(from.ymd().1)}</span> };
        match act {
            Some(act) => view! { <button type="button" class=on aria-pressed=m.on.to_string() on:click=move |_| act.run(from)>{inside}</button> }.into_any(),
            None => view! { <div class=on>{inside}</div> }.into_any(),
        }
    }).collect_view();
    view! { <div class="bars">{all}</div> }.into_any()
}

/// A line that fills its box. It reads from the right in Arabic.
pub fn line(points: &[Cents]) -> AnyView {
    let (low, high) = (points.iter().min().copied().unwrap_or(0) as f64, points.iter().max().copied().unwrap_or(0) as f64);
    let last = (points.len().max(2) - 1) as f64;
    let path = points.iter().enumerate().map(|(i, v)| {
        let y = if high > low { 56.0 - (*v as f64 - low) / (high - low) * 50.0 } else { 30.0 };
        format!("{}{:.1} {y:.1}", if i == 0 { "M" } else { "L" }, i as f64 / last * 300.0)
    }).collect::<String>();
    let draw = format!(r#"<path class="area" d="{path}L300 60L0 60Z"/><path class="ln" d="{path}" vector-effect="non-scaling-stroke"/>"#);
    view! { <svg class="line flip" viewBox="0 0 300 60" preserveAspectRatio="none" aria-hidden="true" inner_html=draw></svg> }.into_any()
}
/// The waves behind the balance of the purple look.
pub fn waves() -> AnyView {
    let draw = (0..9).map(|i| i * 22).map(|y| format!(r#"<path d="M-10 {}C60 {} 120 {} 200 {y}S320 {} 420 {}"/>"#, y - 20, y - 60, y + 50, y - 50, y + 10)).collect::<String>();
    view! { <svg class="wave" viewBox="0 0 400 180" preserveAspectRatio="none" aria-hidden="true" inner_html=draw></svg> }.into_any()
}
