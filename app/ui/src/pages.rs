use crate::app::{App, Draft, Feature, Look, Page, SHAPES, Sheet, app};
use crate::device;
use crate::parts::*;
use crate::sample::Sample;
use crate::sheets::{field, pick};
use crate::words as w;
use leptos::prelude::*;
use money::*;

pub fn page(p: Page) -> AnyView {
    let app = app();
    match p {
        Page::Feature(f) if !app.features.with_untracked(|x| x.contains(&f)) => view! { <Home/> }.into_any(),
        Page::Home => view! { <Home/> }.into_any(),
        Page::All => view! { <All/> }.into_any(),
        Page::Accounts => view! { <Accounts/> }.into_any(),
        Page::Account(id) => view! { <AccountPage id/> }.into_any(),
        Page::Person(id) => view! { <PersonPage id/> }.into_any(),
        Page::More => view! { <More/> }.into_any(),
        Page::Settings { features } => view! { <Settings features/> }.into_any(),
        Page::Appearance => view! { <Appearance/> }.into_any(),
        Page::Examples => view! { <Examples/> }.into_any(),
        Page::Feature(f) => match f {
            Feature::Bills => view! { <Bills/> }.into_any(),
            Feature::Debts => narrow(debts),
            Feature::Saving => narrow(|| aside_page(Use::Save)),
            Feature::Investing => narrow(|| aside_page(Use::Invest)),
            Feature::Goals => narrow(goals_page),
            Feature::Budgets => narrow(budgets_page),
            Feature::Forecast => narrow(forecast),
            Feature::Reports => view! { <Reports/> }.into_any(),
        },
    }
}
fn narrow(body: impl Fn() -> AnyView + Send + Sync + 'static) -> AnyView {
    view! { <div class="fp">{body}</div> }.into_any()
}

// ---- the menu and the top of each page ----

fn title(app: App) -> (String, String) {
    let words = |(a, b): (&str, &str)| (a.to_string(), b.to_string());
    let home = || (w::home().to_string(), w::full_day(app.today.get()));
    match app.page.get() {
        Page::Feature(f) if !app.has(f) => home(),
        Page::Home => home(),
        Page::All => words((w::all(), "")),
        Page::Accounts => words((w::accounts(), "")),
        Page::Account(id) => (app.view.with(|b| b.account(&id).map_or(w::account().into(), |a| a.name.clone())), String::new()),
        Page::Person(id) => (app.view.with(|b| b.people.iter().find(|p| p.id == id).map_or(w::who().into(), |p| p.name.clone())), String::new()),
        Page::More => words((w::more(), "")),
        Page::Settings { .. } => words((w::settings(), "")),
        Page::Appearance => words((w::appearance(), "")),
        Page::Examples => words((w::examples(), "")),
        Page::Feature(Feature::Bills) => (w::bills().into(), w::month(app.now.get().period)),
        Page::Feature(f) => words(f.words()),
    }
}

/// Stays in place while the page under it changes, so the search box keeps its text.
#[component]
pub fn Top() -> impl IntoView {
    let app = app();
    let back = move || match app.page.get() {
        Page::Account(_) => Some("#/accounts"),
        Page::Person(_) => Some("#/debts"),
        Page::Examples | Page::Appearance => Some("#/settings"),
        _ if app.wide() => None,
        Page::Feature(Feature::Bills) | Page::Home | Page::All | Page::More => None,
        Page::Accounts if !app.has(Feature::Bills) => None,
        _ => Some("#/more"),
    };
    let soon = move || {
        let (today, usual) = (app.today.get(), app.reminder.get());
        app.notifications.get() && app.view.with(|b| {
            b.occurrences(today).iter().any(|o| o.settled_on.is_none()) || b.notices(today.add(-2), today, usual).iter().any(|n| n.early)
        })
    };
    let dark = move || app.is_dark();
    view! {
        <header class="top1">
            {move || match back() {
                Some(to) => view! { <a class="ib" href=to aria-label=w::back()>{icon("back", "flip")}</a> }.into_any(),
                None => (!app.wide()).then(|| view! { <span class="mark">{logo()}</span> }).into_any(),
            }}
            <div><h1><bdi>{move || title(app).0}</bdi></h1>{move || Some(title(app).1).filter(|s| !s.is_empty()).map(|s| view! { <p>{s}</p> })}</div>
            {move || app.wide().then(search_box)}
            {move || app.has(Feature::Bills).then(|| view! { <a class="ib bell" class:dot=soon href="#/bills" aria-label=w::bills()>{icon("bell", "")}</a> })}
            {move || if app.wide() {
                view! {
                    <button type="button" class="ib" aria-label=move || if dark() { w::light() } else { w::dark() } on:click=move |_| app.dark.set(Some(!app.is_dark()))>{move || icon(if dark() { "sun" } else { "moon" }, "")}</button>
                    {add_button(w::add_expense(), Sheet::Entry(Draft::default()))}
                }.into_any()
            } else {
                view! { <a class="ib" href="#/settings" aria-label=w::settings()>{icon("settings", "")}</a> }.into_any()
            }}
        </header>
    }
}

fn search_box() -> AnyView {
    let app = app();
    view! {
        <label class="find">{icon("search", "")}<input type="search" dir="auto" autocomplete="off" placeholder=w::search() aria-label=w::search() prop:value=app.search
            on:input=move |e| {
                app.search.set(event_target_value(&e));
                if app.page.get_untracked() != Page::All { app.go("all") }
            }/></label>
    }.into_any()
}

#[component]
pub fn Nav() -> impl IntoView {
    let app = app();
    let link = move |path: &'static str, picture: &'static str, name: &'static str, on: fn(&Page, bool) -> bool| view! {
        <a href=format!("#/{path}") title=move || app.wide().then_some(name) aria-current=move || app.page.with(|p| on(p, app.has(Feature::Bills))).then_some("page")>{icon(picture, "")}<span>{name}</span></a>
    }.into_any();
    let feature = move |f: Feature| {
        let on = move || app.page.with(|p| *p == Page::Feature(f) || f == Feature::Debts && matches!(p, Page::Person(_)));
        let waits = move || (f == Feature::Bills).then(|| bills_of(app).0.len()).filter(|n| *n > 0);
        view! { <a href=format!("#/{}", f.id()) title=f.words().0 aria-current=move || on().then_some("page")>{icon(f.id(), "")}<span>{f.words().0}</span>{move || waits().map(|n| view! { <u>{n}</u> })}</a> }
    };
    let home = move || link("", "home", w::home(), |p, _| *p == Page::Home);
    let all = move || link("all", "all", w::all(), |p, _| *p == Page::All);
    let accounts = move || link("accounts", "accounts", w::accounts(), |p, _| matches!(p, Page::Accounts | Page::Account(_)));
    move || if app.wide() {
        view! {
            <nav class="nav" aria-label=w::menu()>
                <p class="brand">{logo()}<span>"T tracker"</span></p>
                <div class="items">{home()}{all()}{accounts()}{move || Feature::ALL.into_iter().filter(|f| app.has(f.0)).map(|f| feature(f.0)).collect_view()}</div>
                {link("settings", "settings", w::settings(), |p, _| matches!(p, Page::Settings { .. } | Page::Appearance | Page::Examples))}
            </nav>
        }.into_any()
    } else {
        view! {
            <nav class="nav" aria-label=w::menu()>
                {home()}{all()}
                <button type="button" class="fab" aria-label=w::add_expense() on:click=move |_| app.open(Sheet::Entry(Draft::default()))>{icon("plus", "")}</button>
                {move || if app.has(Feature::Bills) { link("bills", "bills", w::bills(), |p, _| *p == Page::Feature(Feature::Bills)) } else { accounts() }}
                {link("more", "more", w::more(), |p, bills| !matches!(p, Page::Home | Page::All | Page::Feature(Feature::Bills)) && (bills || !matches!(p, Page::Accounts | Page::Account(_))))}
            </nav>
        }.into_any()
    }
}

#[component]
pub fn ToastLine() -> impl IntoView {
    let app = app();
    view! {
        <div class="toast-place" role="status">
            {move || app.toast.get().map(|t| view! {
                <div class="toast"><span>{t.text}</span>
                    {t.undo.map(|before| view! {
                        <button type="button" on:click=move |_| { app.book.set(before.clone()); app.toast.set(None) }>{w::undo()}</button>
                    })}
                </div>
            })}
        </div>
    }
}

// ---- the first opening ----

pub fn agreement_text() -> AnyView {
    [w::agreement_1(), w::agreement_2(), w::agreement_3()].map(|t| view! { <p>{t}</p> }).collect_view().into_any()
}

fn pick_language(app: App) -> AnyView {
    seg(w::language(), "", w::LANGS.iter().enumerate().map(|(i, l)| choice(l.1, move || app.words.get().0 == i, move || app.set_lang(i))).collect())
}

/// The file did not open. Nothing else shows, so nothing can be written over it.
#[component]
pub fn NotOpen(why: String) -> impl IntoView {
    view! { <div class="app d1 p"><div class="agreement"><span class="mark">{logo()}</span><h1>{w::not_open()}</h1><p>{w::not_open_more()}</p><p class="ex">{why}</p></div></div> }
}

#[component]
pub fn Agreement() -> impl IntoView {
    let app = app();
    let read = RwSignal::new(false);
    view! {
        <main class="agreement">
            <span class="mark">{logo()}</span>
            {pick_language(app)}
            <h1>{w::before()}</h1>
            {agreement_text()}
            <label class="tick"><input type="checkbox" on:change=move |e| read.set(event_target_checked(&e))/>{w::agree()}</label>
            <button type="button" class="add" disabled=move || !read.get() on:click=move |_| if read.get_untracked() { app.agreed.set(Some(crate::device::today())) }>{w::continue_()}</button>
        </main>
    }
}

// ---- entries in a list ----

fn account_name(b: &Book, id: &str) -> String {
    b.account(id).map_or(String::new(), |a| a.name.clone())
}

#[derive(Clone, Copy, PartialEq)]
enum Under {
    Day,
    Category,
}

/// `inside` is the account whose page shows the row, so a move gets the right sign.
fn entry_row(b: &Book, e: &Entry, inside: Option<&str>, under: Under) -> AnyView {
    let app = app();
    let person = e.person.as_deref().and_then(|p| b.people.iter().find(|x| x.id == p)).map(|p| p.name.clone());
    let to = e.to.as_deref().unwrap_or("");
    let category = e.category.as_deref().unwrap_or(if e.kind == Kind::Income { "salary" } else { "other" });
    let (name, sub, tile) = match e.kind {
        Kind::Expense | Kind::Income => (if e.name.is_empty() { category_name(b, category) } else { e.name.clone() }, category_name(b, category), category_tile(category)),
        Kind::Move => (w::move_between(&account_name(b, &e.account), &account_name(b, to)),
            e.goal.as_deref().and_then(|g| b.goals.iter().find(|x| x.id == g)).map_or(w::move_().into(), |g| w::move_for(&g.name)), tile("all", "var(--k-other)".into())),
        k if k.is_debt() => (person.unwrap_or_default(), w::kind(k).into(), tile("debts", "var(--k-transport)".into())),
        k => {
            let first = k == Kind::FixUp && b.entries.iter().find(|x| x.account == e.account).is_some_and(|x| x.id == e.id) && b.account(&e.account).is_some_and(|a| a.opening == 0);
            (if first { w::started_with() } else { w::kind(k) }.into(), account_name(b, &e.account), tile("accounts", "var(--k-other)".into()))
        }
    };
    let sub = if under == Under::Day { w::past_day(e.date, app.today.get_untracked()) } else { sub };
    let change = inside.map(|id| effect(e, id));
    let sign = match change {
        Some(c) if c > 0 => "+",
        Some(_) => "-",
        None if e.kind == Kind::Move => "",
        None if e.kind.comes_in() => "+",
        None => "-",
    };
    let class = if sign == "+" { "in-m" } else { "" };
    let id = e.id.clone();
    Row { tile: Some(tile), name, sub, end: Some(view! { <span class=class>{signed(e.amount, sign)}</span> }.into_any()), act: None }
        .on(move || app.open(Sheet::Entry(Draft { edit: Some(id.clone()), ..Draft::default() }))).view()
}

// ---- home: what do I have, what came in, what went out? ----

/// What is waiting and what is paid this month. What was due before and has no answer also waits.
/// What waits until the end of the month, and what was paid in it.
fn bills_of(app: App) -> (Vec<Occurrence>, Vec<Occurrence>) {
    let month = app.now.get().period;
    app.view.with(|b| {
        (b.occurrences(month.to).into_iter().filter(|o| o.settled_on.is_none()).collect(), b.paid(month))
    })
}

#[component]
fn Home() -> impl IntoView {
    let app = app();
    let new_user = Memo::new(move |_| app.view.with(|b| b.entries.is_empty() && b.accounts.iter().all(|a| a.opening == 0)));
    let totals = Memo::new(move |_| {
        let p = app.now.get().period;
        app.view.with(|b| b.totals(Period { from: p.from, to: app.today.get() }))
    });
    let start = move || new_user.get().then(|| card(w::start_here(), "start", (), view! {
        <div class="two-b">{add_button(w::first_expense(), Sheet::Entry(Draft::default()))}
        <button type="button" class="sm" on:click=move |_| app.open(Sheet::Count("cash".into()))>{w::type_cash()}</button></div>
    }));
    let io = move || {
        let t = totals.get();
        view! { <div class="io"><section class="c-in">{icon("down", "")}<h2>{w::income_month()}</h2>{big(t.income)}</section><section class="c-out">{icon("up", "")}<h2>{w::spent_month()}</h2>{big(t.expenses)}</section></div> }
    };
    let months = move || {
        let now = app.now.get().period.from;
        let all = months_to(app, now);
        // One month alone says nothing that the card above does not say.
        (all.iter().filter(|m| m.value > 0).count() > 1).then(|| card(w::by_month(), "bc", view! { <small class="hint">{w::so_far(now.ymd().1)}</small> }, bars(all, None)))
    };
    let spent_on = move || {
        let parts = app.view.with(|b| parts(b, &totals.get().categories, 4));
        card(w::by_category(), "", (), if parts.is_empty() { hint(w::nothing_spent()) } else { view! { <div class="pw">{cake(&parts)}{legend(&parts, !app.wide())}</div> }.into_any() })
    };
    let latest = move || app.view.with(|b| {
        let today = app.today.get();
        let n = if app.wide() && app.size.get().short { 3 } else { 4 };
        let rows: Vec<_> = b.find(&Filter { to: Some(today), ..Filter::default() }).into_iter().take(n).map(|e| entry_row(b, e, None, Under::Day)).collect();
        card(w::latest(), "bare", see_all("all"), if rows.is_empty() { hint(w::no_entries()) } else { list(rows) })
    });
    let coming = move || {
        let waiting = bills_of(app).0;
        let rows: Vec<_> = waiting.iter().take(3).map(|o| bill_box(app, o)).collect();
        card(w::upcoming(), "bare", see_all("bills"), if rows.is_empty() { hint(w::none_left()) } else { rows.into_any() })
    };
    move || if !app.wide() {
        view! { {start}{balance}{question}{io}{months}{spent_on}{latest} }.into_any()
    } else {
        view! {
            <div class="g1">
                <div class="colm">
                    {start}
                    <div class="r">{balance}{io}</div>
                    {question}
                    <div class="r gr">{months}{spent_on}</div>
                    <div class="r">{latest}{move || app.has(Feature::Budgets).then(|| card(w::budgets(), "", see_all("budgets"), budget_rows(if app.size.get().short { 3 } else { 4 })))}</div>
                </div>
                <aside>
                    {week(app.day, |_| ())}
                    {move || { let d = app.day.get(); view! { <div class="dayl"><h3>{w::full_day(d)}</h3>{day_list(d, 3)}</div> } }}
                    {move || app.has(Feature::Bills).then(coming)}
                    {move || app.has(Feature::Goals).then(|| card(w::goals(), "bare", see_all("goals"), goal_rows(2)))}
                </aside>
            </div>
        }.into_any()
    }
}

/// Six months, the last one is the month of `to`.
fn months_to(app: App, to: Day) -> Vec<Month> {
    let today = app.today.get();
    app.view.with(|b| (0..6).rev().map(|i| {
        let p = to.months_later(-i).period(b.start_day);
        Month { from: p.from, value: b.totals(Period { from: p.from, to: p.to.min(today) }).expenses, on: i == 0 }
    }).collect())
}

/// What there is to spend, where it is, and what stays after the bills.
fn balance() -> AnyView {
    let app = app();
    let (v, today) = (app.now.get(), app.today.get());
    app.view.with(|b| {
        let mut places: Vec<_> = b.accounts.iter().filter(|a| a.usage == Use::Spend && !a.archived).map(|a| (a.name.clone(), b.balance(&a.id, today))).collect();
        places.sort_by_key(|p| std::cmp::Reverse(p.1));
        let (more, centimes) = (places.len() > 2, places.len() > 1 && places.iter().any(|p| p.1 % 100 != 0));
        places.truncate(2);
        if places.len() < 2 {
            places.clear();
        }
        let points: Vec<_> = (v.period.from.0 - 1..=today.0).map(|d| b.spendable(Day(d))).collect();
        let used = v.planned_left + v.debts_due + v.reserved;
        let warn = match v.danger() {
            0 => None,
            _ if v.spendable < 0 => Some(w::over_have(-v.spendable)),
            c => Some(w::short_bills(c, v.period.to)),
        };
        view! {
            <section class="bal">
                {if app.shaped("top-waves") { waves() } else { view! { <div class="lnb">{line(&points)}</div> }.into_any() }}
                <h2>{w::have()}</h2>{big_as(v.spendable, centimes)}
                <div class="facts">
                    {places.into_iter().map(|(name, c)| view! { <div><small><bdi>{name}</bdi></small>{amount_as(c, centimes)}</div> }).collect_view()}
                    {more.then(|| see_all("accounts"))}
                    {(used > 0 && warn.is_none()).then(|| view! { <button type="button" on:click=move |_| app.open(Sheet::Why)><small>{w::left_for_you()}</small>{amount(v.free)}<small class="as">{w::after_bills()}</small></button> })}
                </div>
                {warn.map(|t| view! { <button type="button" class="warn" on:click=move |_| app.open(Sheet::Why)>{t}</button> })}
            </section>
        }.into_any()
    })
}

/// The one question of the moment: a bill that is due, then an unusual expense, then money to set aside.
fn question() -> Option<AnyView> {
    let app = app();
    let today = app.today.get();
    let due: Vec<_> = if app.has(Feature::Bills) { app.view.with(|b| b.occurrences(today)).into_iter().filter(|o| o.settled_on.is_none()).collect() } else { vec![] };
    if let [o] = &due[..] {
        return Some(view! { <section class="card question">{ask(app, o)}</section> }.into_any());
    }
    if !due.is_empty() {
        let boxes = due.iter().take(3).map(|o| bill_box(app, o)).collect_view();
        return Some(card(&w::wait_for_you(due.len()), "question", (due.len() > 3).then(|| see_all("bills")), view! { <div>{boxes}</div>{pay_all(app, &due)} }));
    }
    if app.must_ask() {
        return Some(allow_card(app));
    }
    let v = app.now.get();
    if app.has(Feature::Forecast) && app.has(Feature::Bills) && today == v.period.from && !app.asked_unusual.get() {
        return Some(view! {
            <section class="card question">
                <p>{w::unusual()}</p>
                <div class="two-b">
                    <button type="button" class="add" on:click=move |_| app.open(Sheet::Planned(None))>{w::yes_add()}</button>
                    <button type="button" class="sm" on:click=move |_| app.asked_unusual.set(true)>{w::no()}</button>
                </div>
            </section>
        }.into_any());
    }
    // Saving is filled first, then investing. Only what the bills leave.
    let can_save = v.save.left.min(v.reserved);
    let (usage, can, all) = if can_save > 0 { (Use::Save, can_save, v.save.left) } else { (Use::Invest, v.invest.left.min(v.reserved), v.invest.left) };
    (can > 0 && !app.not_now.get()).then(|| {
        let place = app.view.with(|b| b.accounts.iter().find(|a| a.usage == usage && !a.archived).cloned());
        view! {
            <section class="card question">
                <p>{w::set_aside(can, all, place.as_ref().map(|a| a.name.as_str()), usage)}</p>
                <div class="two-b">
                    {move_button(can, usage, place.map(|a| a.id))}
                    <button type="button" class="sm" on:click=move |_| app.not_now.set(true)>{w::not_now()}</button>
                </div>
            </section>
        }.into_any()
    })
}

/// "Did you pay it?" and its three answers.
pub fn ask(app: App, o: &Occurrence) -> AnyView {
    let (add, not, change, income) = (o.clone(), o.clone(), o.clone(), o.income);
    let today = app.today.get_untracked();
    view! {
        <p>{w::ask(&o.name, o.amount, income)}</p>
        {(o.due != today).then(|| view! { <small>{w::due(o.due, today)}</small> })}
        <div class="two-b">
            <button type="button" class="add" on:click=move |_| { app.close(); app.answer(&add, Some(add.amount)) }>{if income { w::got_it() } else { w::paid_it() }}</button>
            <button type="button" class="sm" on:click=move |_| { app.close(); app.answer(&not, None) }>{w::not_this_time()}</button>
            <button type="button" class="sm" on:click=move |_| app.open(Sheet::ChangeAmount(change.clone()))>{w::change_amount()}</button>
        </div>
    }.into_any()
}
fn pay_all(app: App, due: &[Occurrence]) -> Option<AnyView> {
    let due: Vec<_> = due.iter().filter(|o| !o.income).cloned().collect();
    (due.len() > 1).then(|| view! { <button type="button" class="sm" on:click=move |_| app.pay_all(&due)>{w::paid_all()}</button> }.into_any())
}
/// Says why before the phone asks.
fn allow_card(app: App) -> AnyView {
    view! {
        <section class="card question">
            <p>{w::why_allow()}</p>
            <div class="two-b">
                <button type="button" class="add" on:click=move |_| device::allow()>{w::allow()}</button>
                <button type="button" class="sm" on:click=move |_| app.notifications.set(false)>{w::no_notices()}</button>
            </div>
        </section>
    }.into_any()
}

/// Opens the move, already filled in. Without an account for it, makes one first.
fn move_button(amount: Cents, usage: Use, to: Option<String>) -> AnyView {
    let app = app();
    view! {
        <button type="button" class="add" on:click=move |_| app.open(match &to {
            Some(to) => Sheet::Entry(Draft { kind: Some(Kind::Move), amount: Some(amount), to: Some(to.clone()), ..Draft::default() }),
            None => Sheet::NewAccount(usage),
        })>{w::move_money()}</button>
    }.into_any()
}

/// Stands for "no day is chosen".
const NO_DAY: Day = Day(i32::MIN / 2);

/// Seven days from Monday, with a dot under each day that has an entry.
fn week(day: RwSignal<Day>, chose: fn(App)) -> AnyView {
    let app = app();
    let monday = |d: Day| d.add(-((d.weekday() as i32 + 6) % 7));
    let (chosen, today) = (day.get_untracked(), app.today.get_untracked());
    let first = RwSignal::new(monday(if chosen == NO_DAY { today } else { chosen }));
    let has = move |d: Day| app.book.with(|b| b.entries.iter().any(|e| e.date == d));
    view! {
        <section class="wkc">
            <header>
                <button type="button" class="ib" aria-label=w::prev() on:click=move |_| first.update(|d| *d = d.add(-7))>{icon("back", "flip")}</button>
                <h2>{move || { let (from, today) = (first.get(), app.today.get()); let (y, m, _) = if (from..=from.add(6)).contains(&today) { today } else { from.add(3) }.ymd(); format!("{} {y}", w::month_name(m)) }}</h2>
                <button type="button" class="ib" aria-label=w::next() on:click=move |_| first.update(|d| *d = d.add(7))>{icon("next", "flip")}</button>
            </header>
            <div class="wk7">{move || (0..7).map(|i| first.get().add(i)).map(|d| view! {
                <button type="button" class:today=move || d == app.today.get() aria-pressed=move || (day.get() == d).to_string() aria-label=w::full_day(d) on:click=move |_| { day.set(d); chose(app) }>
                    <small>{w::short_day(d)}</small><b>{d.ymd().2}</b><i class:on=move || has(d)></i>
                </button>
            }).collect_view()}</div>
        </section>
    }.into_any()
}
fn day_list(day: Day, max: usize) -> AnyView {
    let app = app();
    app.view.with(|b| {
        let rows: Vec<_> = b.entries.iter().rev().filter(|e| e.date == day).take(max).map(|e| entry_row(b, e, None, Under::Category)).collect();
        if rows.is_empty() { hint(if day > app.today.get() { w::day_future() } else { w::nothing_day() }) } else { list(rows) }
    })
}

// ---- all transactions ----

#[component]
fn All() -> impl IntoView {
    let app = app();
    let new = || RwSignal::new(String::new());
    let (group, account, category, from, to) = (new(), new(), new(), new(), new());
    let day = RwSignal::new(NO_DAY);
    let (open, shown) = (RwSignal::new(false), RwSignal::new(50));
    let filters = [group, account, category, from, to];
    let any = move || filters.iter().any(|f| !f.get().is_empty());
    let all = |list: Vec<(String, String)>| [(String::new(), w::filter_all().to_string())].into_iter().chain(list).collect::<Vec<_>>();
    let (accounts, categories) = app.view.with_untracked(|b| (
        all(b.accounts.iter().map(|a| (a.id.clone(), a.name.clone())).collect()),
        all(b.categories.iter().map(|c| (c.id.clone(), c.name.clone())).collect()),
    ));
    let filter = Memo::new(move |_| {
        let some = |s: RwSignal<String>| Some(s.get()).filter(|s| !s.is_empty());
        let one = Some(day.get()).filter(|d| *d != NO_DAY);
        shown.set(50);
        Filter {
            text: app.search.get(), group: group.get().parse::<usize>().ok().map(|i| w::groups()[i].0),
            account: some(account), category: some(category), from: one.or(Day::parse(&from.get())), to: one.or(Day::parse(&to.get())),
        }
    });
    let kinds = move || {
        let mut out = vec![choice(w::filter_all(), move || group.get().is_empty(), move || group.set(String::new()))];
        out.extend(w::groups().into_iter().enumerate().filter(|(_, g)| match g.0 {
            Group::Debt => app.has(Feature::Debts),
            Group::Move => app.view.with(|b| b.accounts.len() > 1),
            Group::Correction => false,
            _ => true,
        }).map(|(i, g)| choice(g.1, move || group.get() == i.to_string(), move || group.set(i.to_string()))));
        seg(w::all(), "", out)
    };
    let found = move || app.view.with(|b| {
        let (found, today) = (b.find(&filter.get()), app.today.get());
        if found.is_empty() {
            let d = day.get();
            return view! { <div role="status">{hint(if b.entries.is_empty() { w::no_entries() } else if d == NO_DAY { w::not_found() } else if d > today { w::day_future() } else { w::nothing_day() })}</div> }.into_any();
        }
        let sum = |k| found.iter().filter(|e| e.kind == k).map(|e| e.amount).sum::<Cents>();
        let (n, spent, came) = (found.len(), sum(Kind::Expense), sum(Kind::Income));
        let days = found[..n.min(shown.get())].chunk_by(|a, b| a.date == b.date).map(|day| view! {
            <h3>{w::past_day(day[0].date, today)}</h3>{list(day.iter().map(|e| entry_row(b, e, None, Under::Category)).collect())}
        }).collect_view();
        let more = (n > shown.get()).then(|| view! { <button type="button" class="sm" on:click=move |_| shown.update(|n| *n += 100)>{w::show_more()}</button> });
        view! {
            <p class="found" role="status"><span>{w::found(n)}</span>
                {(spent > 0).then(|| view! { <span>{w::spent()}" "{amount(spent)}</span> })}
                {(came > 0).then(|| view! { <span>{w::came()}" "{amount(came)}</span> })}</p>
            {days}{more}
        }.into_any()
    });
    let month = move || {
        let (p, today) = (app.now.get().period, app.today.get());
        let t = app.view.with(|b| b.totals(Period { from: p.from, to: today }));
        (t.income > 0).then(|| {
            let pct = t.expenses * 100 / t.income;
            view! { <section class="card sp"><p>{w::spent_of(t.expenses, t.income)}</p><div class="pb"><i style:width=format!("{}%", pct.clamp(18, 100))>{format!("{pct}%")}</i>{(pct < 100).then(|| view! { <b>{w::left_pct(100 - pct)}</b> })}</div></section> }
        })
    };
    view! {
        {move || (!app.wide()).then(search_box)}
        <div class="alls">
            // While a phone searches, the results come first.
            <div class:away=move || !app.wide() && !app.search.with(String::is_empty)>
                {week(day, |_| ())}
                {move || (day.get() != NO_DAY).then(|| view! { <button type="button" class="lk" on:click=move |_| day.set(NO_DAY)>{w::all_days()}</button> })}
                {month}
            </div>
            <section class="card">
                {kinds}
                <button type="button" class="lk" aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>{w::filters()}</button>
                {move || open.get().then(|| view! {
                    <div class="two">{pick(w::category(), category, categories.clone())}{pick(w::account(), account, accounts.clone())}{field(w::from(), "date", from)}{field(w::to(), "date", to)}</div>
                })}
                {move || any().then(|| view! { <button type="button" class="lk" on:click=move |_| filters.iter().for_each(|f| f.set(String::new()))>{w::clear()}</button> })}
                {found}
            </section>
        </div>
    }
}

// ---- bills: what is coming? ----

fn bill_box(app: App, o: &Occurrence) -> AnyView {
    let today = app.today.get();
    let (_, m, d) = o.due.ymd();
    let (open, pay, income, paid) = (o.clone(), o.clone(), o.income, o.settled_on.is_some());
    let sub = if paid { w::paid_on(o.settled_on.unwrap_or(o.due)) } else { w::due(o.due, today) };
    // What is paid opens the transaction itself.
    let entry = app.view.with(|b| b.entries.iter().find(|e| e.planned.as_ref() == Some(&o.id)).map(|e| e.id.clone()));
    let act = move |_| match &entry {
        Some(id) if paid => app.open(Sheet::Entry(Draft { edit: Some(id.clone()), ..Draft::default() })),
        _ if paid => (),
        _ => app.open(Sheet::Planned(Some(open.clone()))),
    };
    view! {
        <div class="bb" class:ok=paid>
            <button type="button" class="dtl" on:click=act>
                <span class="dt2"><b>{d}</b><span>{w::short_month(m)}</span></span>
                <span class="what"><b><bdi>{o.name.clone()}</bdi></b><small>{sub}</small></span>
                {signed(o.amount, if income { "+" } else { "" })}
            </button>
            {(!paid).then(|| view! { <button type="button" class="sm" on:click=move |_| app.answer(&pay, Some(pay.amount))>{if income { w::got_it() } else { w::paid_it() }}</button> })}
        </div>
    }.into_any()
}

#[component]
fn Bills() -> impl IntoView {
    let app = app();
    let calendar = move || {
        let (month, today) = (app.now.get().period, app.today.get());
        let (waiting, done) = bills_of(app);
        let lead = (month.from.weekday() + 6) % 7;
        let days = month.days().map(|d| {
            let on = |l: &[Occurrence]| l.iter().filter(|o| o.due == d).map(|o| o.amount).sum::<Cents>();
            let (due, paid) = (on(&waiting), on(&done));
            let total = (due + paid) / 100;
            let text = if total >= 10_000 { format!("{}k", total / 1000) } else { w::num(total * 100) };
            view! { <span class="day" class:now=d == today class:due={due > 0} class:pd={due == 0 && paid > 0}><b>{d.ymd().2}</b>{(total > 0).then(|| view! { <small dir="ltr">{text}</small> })}</span> }
        }).collect_view();
        view! {
            <section class="card cal">
                <div class="wk">{(0..7).map(|i| view! { <span>{w::short_day(Day(4 + i))}</span> }).collect_view()}</div>
                <div class="grid">{(0..lead).map(|_| view! { <span></span> }).collect_view()}{days}</div>
            </section>
        }
    };
    let lists = move || {
        let (waiting, done) = bills_of(app);
        let (month, today) = (app.now.get().period, app.today.get());
        let left: Cents = waiting.iter().filter(|o| !o.income).map(|o| o.amount).sum();
        // The next day of each bill that has nothing more this month.
        let later: Vec<_> = app.view.with(|b| {
            let mut seen: Vec<String> = waiting.iter().map(|o| o.rule.clone()).collect();
            b.occurrences(today.add(370)).into_iter().filter(|o| {
                let new = o.due > month.to && o.settled_on.is_none() && !seen.contains(&o.rule);
                if new {
                    seen.push(o.rule.clone());
                }
                new
            }).collect()
        });
        let boxes = |l: &[Occurrence]| l.iter().map(|o| bill_box(app, o)).collect_view();
        let due: Vec<_> = waiting.iter().filter(|o| o.due <= today).cloned().collect();
        let none = waiting.is_empty() && done.is_empty() && later.is_empty();
        view! {
            {app.must_ask().then(|| allow_card(app))}
            {sum(w::not_paid(), left)}
            {if none { hint(w::no_bills()) } else if waiting.is_empty() { hint(w::none_left()) } else { boxes(&waiting).into_any() }}
            {pay_all(app, &due)}
            {add_button(w::add_bill(), Sheet::Planned(None))}
            {(!done.is_empty()).then(|| view! { <h3>{w::paid()}</h3>{boxes(&done)} })}
            {(!later.is_empty()).then(|| view! { <h3>{w::later()}</h3>{boxes(&later)} })}
        }
    };
    view! { <div class="bl1"><div>{calendar}</div><div>{lists}</div></div> }
}

// ---- accounts: where is my money? ----

fn account_tile(a: &Account) -> AnyView {
    match a.usage {
        Use::Spend if a.id == "cash" => tile("accounts", "var(--k-food)".into()),
        Use::Spend => tile("home", "var(--k-shopping)".into()),
        Use::Save => tile("saving", "var(--k-fun)".into()),
        Use::Invest => tile("investing", "var(--k-transport)".into()),
    }
}

#[component]
fn Accounts() -> impl IntoView {
    let app = app();
    let body = move || app.view.with(|b| {
        let today = app.today.get();
        let centimes = b.accounts.iter().any(|a| b.balance(&a.id, today) % 100 != 0);
        let row = |a: &Account| {
            let (c, id) = (b.balance(&a.id, today), a.id.clone());
            let sub = if c < 0 { w::below_zero() } else if a.usage != Use::Spend { w::not_counted() } else { "" };
            Row { tile: Some(account_tile(a)), name: a.name.clone(), sub: sub.into(), end: Some(amount_as(c, centimes)), act: None }.on(move || app.go(&format!("accounts/{id}"))).view()
        };
        let (hidden, shown): (Vec<_>, Vec<_>) = b.accounts.iter().filter(|a| app.uses(a.usage)).partition(|a| a.archived);
        let only_spend = b.accounts.iter().all(|a| a.usage == Use::Spend || !app.uses(a.usage));
        view! {
            {plain_card(view! { <div class="sum"><h2>{w::have()}</h2>{big_as(b.spendable(today), centimes)}</div>{list(shown.into_iter().map(row).collect())}
                <button type="button" class="sm" on:click=move |_| app.open(Sheet::NewAccount(Use::Spend))>{w::new_account()}</button> })}
            {(!only_spend).then(|| plain_card(list(vec![Row { tile: Some(tile("check", "var(--k-other)".into())), name: w::net_worth().into(), sub: w::net_worth_is().into(), end: Some(amount(b.net_worth(today))), act: None }.view()])))}
            {(!hidden.is_empty()).then(|| card(w::hidden(), "", (), list(hidden.into_iter().map(row).collect())))}
        }.into_any()
    });
    view! { <div class="fp">{body}</div> }
}

#[component]
fn AccountPage(id: String) -> impl IntoView {
    let app = app();
    let body = move || app.view.with(|b| {
        let today = app.today.get();
        let Some(a) = b.account(&id).cloned() else { return hint(w::no_account()) };
        let value = b.balance(&id, today);
        let plain = |name: &str, sub: String, end: AnyView| Row { name: name.into(), sub, end: Some(end), ..Row::default() }.view();
        let detail = match a.usage {
            Use::Invest => {
                let v = b.investing(&id, today);
                let difference = view! { <span>{signed(v.difference.abs(), if v.difference < 0 { "-" } else { "+" })}{v.percent.map(|p| view! { <small>{w::percent(p)}</small> })}</span> }.into_any();
                vec![plain(w::put_in(), String::new(), amount(v.put_in)), plain(w::worth(), v.typed_on.map_or(String::new(), w::typed_on), amount(v.value)), plain(w::difference(), String::new(), difference)]
            }
            Use::Save if app.has(Feature::Goals) => b.goals.iter().filter(|g| g.account == id).map(|g| (g.name.clone(), b.goal(g, today).saved))
                .chain([(w::not_assigned().to_string(), b.not_assigned(&id, today))])
                .map(|(name, c)| plain(&name, String::new(), amount(c))).collect(),
            _ => vec![],
        };
        let mut mine: Vec<_> = b.entries.iter().filter(|e| effect(e, &id) != 0 && e.date <= today).collect();
        mine.sort_by_key(|e| std::cmp::Reverse(e.date));
        let rows: Vec<_> = mine.into_iter().take(100).map(|e| entry_row(b, e, Some(&id), Under::Day)).collect();
        let spend = a.usage == Use::Spend;
        let other = b.accounts.iter().filter(|x| x.id != id && !x.archived && app.uses(x.usage)).min_by_key(|x| (x.usage == Use::Spend) == spend).map(|x| x.id.clone());
        let move_it = other.map(|other| {
            let (from, to) = if spend { (id.clone(), other) } else { (other, id.clone()) };
            Draft { kind: Some(Kind::Move), account: Some(from), to: Some(to), ..Draft::default() }
        });
        let (count, edit) = (id.clone(), id.clone());
        view! {
            {plain_card(view! {
                {sum(if spend { w::have() } else { w::worth() }, value)}
                {a.archived.then(|| view! { <p class="ex">{w::is_hidden()}</p> })}
                <div class="two-b">
                    {move_it.map(|d| view! { <button type="button" class="add" on:click=move |_| app.open(Sheet::Entry(d.clone()))>{w::move_money()}</button> })}
                    <button type="button" class="sm" on:click=move |_| app.open(Sheet::Count(count.clone()))>{if a.usage == Use::Invest { w::type_value() } else if a.id == "cash" { w::count_cash() } else { w::correct() }}</button>
                    <button type="button" class="sm" on:click=move |_| app.open(Sheet::EditAccount(edit.clone()))>{w::edit_account()}</button>
                </div>
                {(!detail.is_empty()).then(|| list(detail))}
            })}
            {card(w::entries(), "", (), if rows.is_empty() { hint(w::no_entries()) } else { list(rows) })}
        }.into_any()
    });
    view! { <div class="fp">{body}</div> }
}

// ---- debts ----

fn debts() -> AnyView {
    let app = app();
    let today = app.today.get();
    app.view.with(|b| {
        let all: Vec<_> = b.people.iter().map(|p| (p, b.person(&p.id, today))).filter(|p| p.1 != 0).collect();
        let total = |sign: i64| all.iter().map(|p| (p.1 * sign).max(0)).sum::<Cents>();
        let (mine, theirs) = (total(1), total(-1));
        let rows = all.iter().map(|(p, c)| {
            let id = p.id.clone();
            Row { tile: Some(tile("debts", if *c > 0 { "var(--good)" } else { "var(--k-transport)" }.into())), name: w::owes(&p.name, *c), sub: p.due.map_or(String::new(), w::pay_back_by), end: Some(amount(c.abs())), act: None }
                .on(move || app.go(&format!("people/{id}"))).view()
        }).collect();
        plain_card(view! {
            {if all.is_empty() { hint(w::no_debts()) } else { view! {
                <div class="pair2">{(mine > 0).then(|| sum(w::people_owe(), mine))}{(theirs > 0).then(|| sum(w::you_owe_all(), theirs))}</div>
                {list(rows)}
            }.into_any() }}
            {add_button(w::add_debt(), Sheet::Entry(Draft { kind: Some(Kind::Lent), ..Draft::default() }))}
        })
    })
}

#[component]
fn PersonPage(id: String) -> impl IntoView {
    let app = app();
    let body = move || app.view.with(|b| {
        let today = app.today.get();
        let Some(p) = b.people.iter().find(|p| p.id == id).cloned() else { return hint(w::no_person()) };
        let c = b.person(&id, today);
        let rows: Vec<_> = b.entries.iter().rev().filter(|e| e.person.as_deref() == Some(&id)).map(|e| {
            let id = e.id.clone();
            Row { name: w::kind(e.kind).into(), sub: w::past_day(e.date, today), end: Some(amount(e.amount)), ..Row::default() }
                .on(move || app.open(Sheet::Entry(Draft { edit: Some(id.clone()), ..Draft::default() }))).view()
        }).collect();
        let button = |kind: Kind, text: &'static str, amount: Option<Cents>, class: &'static str| {
            let d = Draft { kind: Some(kind), amount, person: Some(p.name.clone()), ..Draft::default() };
            view! { <button type="button" class=class on:click=move |_| app.open(Sheet::Entry(d.clone()))>{text}</button> }
        };
        let buttons = if c < 0 { (button(Kind::PaidBack, w::i_paid(), Some(-c), "add"), button(Kind::Borrowed, w::borrowed_more(), None, "sm")) }
            else if c > 0 { (button(Kind::GotBack, w::they_paid(), Some(c), "add"), button(Kind::Lent, w::lent_more(), None, "sm")) }
            else { (button(Kind::Lent, w::i_lent(), None, "sm"), button(Kind::Borrowed, w::i_borrowed(), None, "sm")) };
        view! {
            {plain_card(view! {
                {sum(w::owed(c), c.abs())}
                {p.due.filter(|_| c != 0).map(|d| view! { <p class="ex">{w::pay_back_by(d)}</p> })}
                <div class="two-b">{buttons}</div>
            })}
            {card(w::history(), "", (), list(rows))}
        }.into_any()
    });
    view! { <div class="fp">{body}</div> }
}

// ---- saving, investing, goals, budgets, the end of the month ----

fn aside_page(usage: Use) -> AnyView {
    let app = app();
    let saving = usage == Use::Save;
    let pct = Memo::new(move |_| app.book.with(|b| { let r = b.rate(app.today.get()); if saving { r.save } else { r.invest } }));
    let wrong = RwSignal::new("");
    let set = move |n: i64| {
        let from = app.today.get_untracked();
        let r = app.book.with_untracked(|b| b.rate(from));
        let new = if saving { Rate { from, save: n, ..r } } else { Rate { from, invest: n, ..r } };
        if new.save + new.invest > 100 {
            return wrong.set(w::at_most_100());
        }
        wrong.set("");
        app.change(w::saved(), move |b| {
            b.rates.retain(|r| r.from != from);
            b.rates.push(new);
        });
    };
    let other = move |e| match event_target_value(&e).trim().parse::<i64>() {
        Ok(n) if (0..=100).contains(&n) => set(n),
        _ => wrong.set(w::need_0_100()),
    };
    let now = move || {
        let v = app.now.get();
        let a = if saving { v.save } else { v.invest };
        let place = app.view.with(|b| b.accounts.iter().find(|a| a.usage == usage && !a.archived).cloned());
        if place.is_none() {
            return view! { {hint(w::need_account())}<button type="button" class="add" on:click=move |_| app.open(Sheet::NewAccount(usage))>{w::new_account()}</button> }.into_any();
        }
        if pct.get() > 0 && a.target == 0 {
            return hint(w::next_income());
        }
        (pct.get() > 0).then(|| view! {
            {sum(w::left_to_aside(), a.left)}
            <p class="ex">{w::done_of(a.done, a.target)}</p>
            {(a.left > 0).then(|| move_button(a.left, usage, place.map(|a| a.id)))}
        }).into_any()
    };
    let places = move || app.view.with(|b| {
        let today = app.today.get();
        let rows: Vec<_> = b.accounts.iter().filter(|a| a.usage == usage && !a.archived).map(|a| {
            let id = a.id.clone();
            let sub = if saving { String::new() } else { b.investing(&a.id, today).percent.map_or(String::new(), |p| format!("{} {}", w::difference(), w::percent(p))) };
            Row { tile: Some(account_tile(a)), name: a.name.clone(), sub, end: Some(amount(b.balance(&a.id, today))), act: None }.on(move || app.go(&format!("accounts/{id}"))).view()
        }).collect();
        (!rows.is_empty()).then(|| list(rows))
    });
    let buttons = [0, 5, 10, 20].map(|n| choice(if n == 0 { w::off().to_string() } else { format!("{n}%") }, move || pct.get() == n, move || set(n)));
    plain_card(view! {
        {now}
        <h3>{w::how_much_aside()}</h3>
        {seg(w::how_much_aside(), "", buttons.into())}
        <label class="field small"><span>{w::another()}</span><input class="in" type="text" inputmode="numeric" autocomplete="off" prop:value=move || pct.get().to_string() on:change=other/></label>
        <p class="err" role="alert">{move || wrong.get()}</p>
        {places}
    })
}

fn goal_rows(max: usize) -> AnyView {
    let app = app();
    let today = app.today.get();
    app.view.with(|b| {
        if b.goals.is_empty() {
            return hint(w::no_goals());
        }
        b.goals.iter().take(max).enumerate().map(|(i, g)| {
            let (x, id) = (b.goal(g, today), g.id.clone());
            let color = format!("var(--k-{})", ["shopping", "food", "fun"][i % 3]);
            let month = match (x.each_month, g.date) { (Some(c), Some(d)) if c > 0 => Some(w::each_month(c, d)), _ => None };
            let part = x.saved as f64 / g.target.max(1) as f64;
            view! {
                <button type="button" class="bud goal" on:click=move |_| app.open(Sheet::Goal(Some(id.clone())))>
                    {tile("goals", color.clone())}<b><bdi>{g.name.clone()}</bdi></b><span class="pc">{format!("{:.0}%", (part * 100.0).floor())}</span>
                    <small>{w::of(x.saved, g.target)}</small>{bar(part, Some(color))}
                    {month.map(|m| view! { <small>{m}</small> })}
                </button>
            }
        }).collect_view().into_any()
    })
}
fn goals_page() -> AnyView {
    plain_card(view! { {goal_rows(99)}{add_button(w::add_goal(), Sheet::Goal(None))} })
}

fn budget_rows(max: usize) -> AnyView {
    let app = app();
    let month = app.now.get().period;
    app.view.with(|b| {
        if b.budgets.is_empty() {
            return hint(w::no_budgets());
        }
        let totals = b.totals(month);
        let planned = b.occurrences(month.to);
        b.budgets.iter().take(max).map(|x| {
            let spent = totals.categories.iter().find(|c| c.0 == x.category).map_or(0, |c| c.1);
            let waiting: Cents = planned.iter().filter(|o| !o.income && o.settled_on.is_none() && o.due >= month.from && o.category.as_deref() == Some(&x.category)).map(|o| o.amount).sum();
            let (used, id) = (spent + waiting, x.category.clone());
            let over = used > x.amount;
            view! {
                <button type="button" class="bud" on:click=move |_| app.open(Sheet::Budget(Some(id.clone())))>
                    {category_tile(&x.category)}<b><bdi>{category_name(b, &x.category)}</bdi></b><span class:bad=over>{w::left_of(x.amount - used, x.amount)}</span>
                    {bar(used as f64 / x.amount.max(1) as f64, Some(if over { "var(--bad)".into() } else { sign_of(&x.category).1 }))}
                </button>
            }
        }).collect_view().into_any()
    })
}
fn budgets_page() -> AnyView {
    plain_card(view! { {budget_rows(99)}{add_button(w::add_budget(), Sheet::Budget(None))} })
}

fn forecast() -> AnyView {
    let app = app();
    let (today, v) = (app.today.get(), app.now.get());
    plain_card(match app.view.with(|b| if b.first_day().is_some() { b.forecast(today) } else { Forecast::Wait(14) }) {
        Forecast::Wait(n) => hint(w::more_days(n)),
        Forecast::Ready { per_day, low, high, lowest, .. } => view! {
            <div class="sum"><h2>{w::guess_for(v.period.to)}</h2><strong class="rng">{w::between(low, high)}" "<i>{w::cur()}</i></strong></div>
            {lowest.map(|d| view! { <p class="err">{w::run_out(d)}</p> })}
            {list(vec![
                Row { name: w::left_for_you().into(), sub: w::after_bills().into(), end: Some(amount(v.free)), ..Row::default() }.on(move || app.open(Sheet::Why)).view(),
                Row { name: w::a_day().into(), end: Some(amount(per_day)), ..Row::default() }.view(),
                Row { name: w::days_left().into(), end: Some(view! { <b>{v.period.to.0 - today.0}</b> }.into_any()), ..Row::default() }.view(),
            ])}
        }.into_any(),
    })
}

// ---- reports: where did the money go? ----

#[component]
fn Reports() -> impl IntoView {
    let app = app();
    let this = app.now.get_untracked().period.from;
    let month = RwSignal::new(this);
    let step = move |n: i32| month.update(|m| *m = m.months_later(n).min(this));
    // The chart keeps its place while a month inside it is chosen.
    let end = Memo::new(move |old: Option<&Day>| match old {
        Some(e) if month.get() <= *e && month.get() > e.months_later(-6) => *e,
        _ => month.get(),
    });
    let numbers = move || app.view.with(|b| {
        let (today, p) = (app.today.get(), month.get().period(b.start_day));
        let before = p.from.add(-1).period(b.start_day);
        let (now, old) = (b.totals(Period { from: p.from, to: p.to.min(today) }), b.totals(before));
        let known = b.first_day().is_some_and(|f| f <= before.to);
        let parts = parts(b, &now.categories, 99);
        let row = |name: &str, end: AnyView| Row { name: name.into(), end: Some(end), ..Row::default() }.view();
        let kept = now.income - now.expenses;
        view! {
            {plain_card(view! {
                {sum(&w::spent_in(p.from.ymd().1), now.expenses)}
                {(known && p.to < today).then(|| view! { <p class="ex">{w::less_than(now.expenses, old.expenses, before.from.ymd().1)}</p> })}
                {if parts.is_empty() { hint(w::no_entries()) } else { view! { <div class="pw">{cake(&parts)}{legend(&parts, true)}</div> }.into_any() }}
            })}
            {card(w::in_and_out(), "", (), list([row(w::income(), signed(now.income, "+")), row(w::expenses(), signed(now.expenses, "-")), row(w::kept(), amount(kept))].into_iter()
                .chain((now.not_recorded > 0).then(|| row(w::not_recorded(), amount(now.not_recorded))))
                .chain((app.uses(Use::Save) || app.uses(Use::Invest) || app.has(Feature::Debts)).then(|| Row { name: w::net_worth().into(), sub: w::net_worth_is().into(), end: Some(amount(b.net_worth(p.to.min(today)))), ..Row::default() }.view())).collect()))}
        }
    });
    view! {
        <div class="fp">
            <section class="card">
                <div class="months">
                    <button type="button" class="ib" aria-label=w::prev() on:click=move |_| step(-1)>{icon("back", "flip")}</button>
                    <h2>{move || app.view.with(|b| w::month(month.get().period(b.start_day)))}</h2>
                    <button type="button" class="ib" aria-label=w::next() disabled={move || month.get() >= this} on:click=move |_| step(1)>{icon("next", "flip")}</button>
                </div>
                {move || {
                    let mut all = months_to(app, end.get());
                    all.iter_mut().for_each(|m| m.on = m.from == month.get());
                    bars(all, Some(Callback::new(move |d| month.set(d))))
                }}
            </section>
            {numbers}
            <p class="note">{w::later_reports()}</p>
        </div>
    }
}

// ---- more and settings ----

#[component]
fn More() -> impl IntoView {
    let app = app();
    let row = move |path: &'static str, picture: &'static str, name: &'static str, sub: &'static str| {
        Row { tile: Some(tile(picture, "var(--link)".into())), name: name.into(), sub: sub.into(), end: Some(icon("next", "flip")), act: None }
            .on(move || app.go(path)).view()
    };
    view! {
        {move || plain_card(list(app.has(Feature::Bills).then(|| row("accounts", "accounts", w::accounts(), "")).into_iter()
            .chain(Feature::ALL.into_iter().filter(|f| f.0 != Feature::Bills && app.has(f.0)).map(|f| row(f.1, f.1, f.0.words().0, ""))).collect()))}
        <h3>{w::settings()}</h3>
        {plain_card(list(vec![row("settings", "settings", w::system(), w::system_sub()), row("settings/appearance", "fun", w::appearance(), w::appearance_sub()), row("settings/features", "more", w::features(), w::features_sub())]))}
    }
}

fn setting(name: &'static str, control: AnyView) -> AnyView {
    view! { <li class="sr"><span>{name}</span>{control}</li> }.into_any()
}

fn system_settings() -> AnyView {
    let app = app();
    let currencies = (0..3).map(|i| choice(w::currency(i), move || app.words.get().1 == i, move || app.set_currency(i))).collect();
    let start = move || app.book.with(|b| b.start_day);
    let set_start = move |n: i32| {
        let day = (start() as i32 + n).clamp(1, 28) as u32;
        app.change(w::saved(), move |b| b.start_day = day);
    };
    let yes_no = |name: &'static str, on: RwSignal<bool>| setting(name, seg(name, "", [(false, w::off()), (true, w::on())].map(|(x, text)| choice(text, move || on.get() == x, move || on.set(x))).into()));
    let remind = move || app.has(Feature::Bills).then(|| view! {
        {yes_no(w::notifications(), app.notifications)}
        {app.notifications.get().then(|| view! {
            {setting(w::remind(), seg(w::remind(), "", [0, 1, 2].map(|n| choice(w::days_before(n), move || app.reminder.get() == n, move || app.reminder.set(n))).into()))}
            {yes_no(w::hide_names(), app.hide)}
        })}
    });
    let link = |name: &'static str, act: Callback<()>| view! { <li><button type="button" class="sr" on:click=move |_| act.run(())><span>{name}</span>{icon("next", "flip")}</button></li> }.into_any();
    let agreed = app.agreed.get_untracked().map_or(String::new(), w::agreed_on);
    view! {
        <ul class="sys">
            {setting(w::language(), pick_language(app))}
            {link(w::appearance(), Callback::new(move |()| app.go("settings/appearance")))}
            {setting(w::currency_(), seg(w::currency_(), "", currencies))}
            {setting(w::month_start(), view! {
                <div class="step"><button type="button" aria-label="-1" disabled=move || start() == 1 on:click=move |_| set_start(-1)>"−"</button><b>{start}</b><button type="button" aria-label="+1" disabled=move || start() == 28 on:click=move |_| set_start(1)>"+"</button></div>
            }.into_any())}
            {remind}
            {link(w::categories(), Callback::new(move |()| app.open(Sheet::Categories)))}
            {link(w::quick(), Callback::new(move |()| app.open(Sheet::Quick)))}
            {link(w::the_agreement(), Callback::new(move |()| app.open(Sheet::Agreement)))}
            {app.sample.get_untracked().map(|_| link(w::examples(), Callback::new(move |()| app.go("examples"))))}
        </ul>
        <p class="note">{w::later_settings()}" "{agreed}</p>
    }.into_any()
}

/// The theme and the shapes, with a small example that changes at once.
#[component]
fn Appearance() -> impl IntoView {
    let app = app();
    let themes = Look::ALL.map(|(l, name, _)| {
        let text = match l { Look::Purple => w::purple(), Look::Navy => w::navy(), Look::Green => w::green() };
        view! { <button type="button" aria-pressed=move || (app.look.get() == l).to_string() on:click=move |_| app.look.set(l)><i class=format!("pic {name}")></i>{text}</button> }.into_any()
    });
    let light = [(None, w::auto()), (Some(false), w::light()), (Some(true), w::dark())].map(|(d, text)| choice(text, move || app.dark.get() == d, move || app.dark.set(d)));
    let part = |name: &'static str, class: &'static str, buttons: Vec<AnyView>| view! { <section><h3>{name}</h3>{seg(name, class, buttons)}</section> }.into_any();
    let shapes = w::shapes().into_iter().enumerate().map(|(i, (name, texts))| {
        let buttons = SHAPES[i].iter().zip(texts).map(|(&class, text)| view! {
            <button type="button" class=class aria-pressed=move || app.shaped(class).to_string() on:click=move |_| app.shape.update(|s| s[i] = class)>{*text}</button>
        }.into_any()).collect();
        part(name, "", buttons)
    }).collect_view();
    let usual = move || app.look.get() == Look::Purple && app.dark.get().is_none() && app.shape.get() == SHAPES.map(|s| s[0]);
    let reset = move |_| {
        app.look.set(Look::Purple);
        app.dark.set(None);
        app.shape.set(SHAPES.map(|s| s[0]));
    };
    let choices = view! {
        <section class="card shp">
            {part(w::theme(), "looks", themes.into())}{part(w::brightness(), "", light.into())}{shapes}
            <button type="button" class="sm" disabled=usual on:click=reset>{w::usual_look()}</button>
        </section>
    };
    view! { <div class=move || if app.wide() { "two-c" } else { "fp" }>{example()}{choices}</div> }
}

/// Nothing in it can be touched.
fn example() -> AnyView {
    let app = app();
    let row = |id: &str, name: &str, c: Cents| Row { tile: Some(category_tile(id)), name: w::known(name).unwrap_or_default().into(), sub: String::new(), end: Some(signed(c, if c > 0 { "+" } else { "" })), act: None }.view();
    let parts = [("bills", 45), ("food", 35), ("fun", 20)].map(|(id, value)| Part { name: String::new(), color: sign_of(id).1, value });
    view! {
        <section class="card demo" inert=true aria-hidden="true">
            <div class="hd">
                <div class="bal">{move || if app.shaped("top-waves") { waves() } else { view! { <div class="lnb">{line(&[3, 5, 4, 7, 6, 9])}</div> }.into_any() }}{big(124_000)}</div>
                {cake(&parts)}<span class="add">{icon("plus", "")}</span>
            </div>
            {list(vec![row("food", "Lunch", -3_500), row("transport", "Taxi", -1_200)])}
            <div class="mini">{["home", "all", "bills", "more"].map(|i| icon(i, "")).collect_view()}</div>
        </section>
    }.into_any()
}

fn feature_settings() -> AnyView {
    let app = app();
    view! {
        <ul class="sys feat">{Feature::ALL.map(|(f, id)| { let (name, does) = f.words(); view! {
            <li><button type="button" class="sr" role="switch" aria-checked=move || app.has(f).to_string() on:click=move |_| app.switch(f)>
                {tile(id, "var(--link)".into())}<span><b>{name}</b><small>{does}</small></span><i class="sw"></i>
            </button></li>
        } }).collect_view()}</ul>
        <p class="note">{w::feature_note()}</p>
    }.into_any()
}

#[component]
fn Settings(features: bool) -> impl IntoView {
    let app = app();
    move || if app.wide() {
        view! { <div class="two-c">{card(w::system(), "", (), system_settings())}{card(w::features(), "", (), feature_settings())}</div> }.into_any()
    } else {
        view! {
            {seg(w::settings(), "tabs", vec![choice(w::system(), move || !features, move || app.go("settings")), choice(w::features(), move || features, move || app.go("settings/features"))])}
            {plain_card(if features { feature_settings() } else { system_settings() })}
        }.into_any()
    }
}

#[component]
fn Examples() -> impl IntoView {
    let app = app();
    view! {
        <div class="fp"><section class="card">{hint(w::examples_are())}
            <ul class="list">{Sample::ALL.map(|(s, _, name)| view! {
                <li><button type="button" class="row" aria-pressed=move || (app.sample.get() == Some(s)).to_string() on:click=move |_| app.load(s)><span class="what"><b>{name}</b></span></button></li>
            }).collect_view()}</ul>
        </section></div>
    }
}
