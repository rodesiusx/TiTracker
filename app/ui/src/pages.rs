use crate::app::{Draft, Page, Sheet, app};
use crate::rose::{Rose, RoseImage};
use crate::sample::Sample;
use crate::words as w;
use leptos::prelude::*;
use money::*;
use wasm_bindgen::JsCast;

pub fn page(p: Page) -> AnyView {
    match p {
        Page::Month => view! { <Month/> }.into_any(),
        Page::Plan => view! { <div class="page"><h1>"Plan"</h1><div class="columns">{plan(false)}</div></div> }.into_any(),
        Page::Accounts => view! { <Accounts/> }.into_any(),
        Page::Account(id) => view! { <AccountPage id/> }.into_any(),
        Page::Person(id) => view! { <PersonPage id/> }.into_any(),
        Page::Stats => view! { <Stats/> }.into_any(),
        Page::StatsMonth(day) => view! { <StatsMonth day/> }.into_any(),
        Page::Me => view! { <Me/> }.into_any(),
    }
}

/// A name on the left, an amount on the right. With `act` the whole row is a button.
#[derive(Default)]
struct Row {
    name: String,
    sub: String,
    amount: String,
    tone: &'static str,
    /// The thin line under the row, 0 to 1.
    line: Option<f64>,
    act: Option<Callback<()>>,
}
impl Row {
    fn on(self, f: impl Fn() + Send + Sync + 'static) -> Row {
        Row { act: Some(Callback::new(move |()| f())), ..self }
    }
    fn view(self) -> AnyView {
        let inside = view! {
            <span class="what">
                <bdi class="name">{self.name}</bdi>
                {(!self.sub.is_empty()).then(|| view! { <span class="sub">{self.sub}</span> })}
            </span>
            <span class=format!("sum {}", self.tone)>{self.amount}</span>
            {self.line.map(|x| view! { <span class="line"><i style:width=format!("{:.1}%", x.clamp(0.0, 1.0) * 100.0)></i></span> })}
        };
        match self.act {
            Some(act) => view! { <button class="row" on:click=move |_| act.run(())>{inside}</button> }.into_any(),
            None => view! { <div class="row">{inside}</div> }.into_any(),
        }
    }
}

fn section(title: impl Into<String>, add: Option<(&'static str, Sheet)>, empty: &'static str, rows: Vec<AnyView>) -> AnyView {
    let app = app();
    let title = title.into();
    let nothing = rows.is_empty() && !empty.is_empty();
    view! {
        <section>
            <div class="head">
                <h2>{title}</h2>
                {add.map(|(label, s)| view! { <button class="text" aria-label=label on:click=move |_| app.open(s.clone())>"Add"</button> })}
            </div>
            {rows}
            {nothing.then(|| view! { <p class="hint">{empty}</p> })}
        </section>
    }.into_any()
}

fn category_name(b: &Book, id: Option<&str>) -> String {
    b.categories.iter().find(|c| Some(c.id.as_str()) == id).map_or("Other".into(), |c| c.name.clone())
}
fn account_name(b: &Book, id: &str) -> String {
    b.account(id).map_or(String::new(), |a| a.name.clone())
}

/// `inside` is the account whose page shows the row, so a move gets the right sign.
fn entry_row(b: &Book, e: &Entry, inside: Option<&str>, dated: bool) -> AnyView {
    let app = app();
    let person = e.person.as_deref().and_then(|p| b.people.iter().find(|x| x.id == p)).map(|p| p.name.clone());
    let to = e.to.as_deref().unwrap_or("");
    let (name, sub) = match e.kind {
        Kind::Expense => (e.name.clone(), category_name(b, e.category.as_deref())),
        Kind::Income => (e.name.clone(), "Income".into()),
        Kind::Move => (format!("{} to {}", account_name(b, &e.account), account_name(b, to)),
            e.goal.as_deref().and_then(|g| b.goals.iter().find(|x| x.id == g)).map_or("Move".into(), |g| format!("Move, for {}", g.name))),
        k if k.is_debt() => (person.unwrap_or_default(), w::kind(k).into()),
        k => (w::kind(k).into(), account_name(b, &e.account)),
    };
    let sub = if dated { format!("{}, {sub}", w::day_month(e.date)) } else { sub };
    let plus = match inside {
        Some(id) => effect(e, id) > 0,
        None => e.kind.comes_in(),
    };
    let fixed = matches!(e.kind, Kind::FixUp | Kind::FixDown | Kind::ValueUp | Kind::ValueDown);
    let id = e.id.clone();
    Row { name, sub, amount: format!("{}{}", if plus { "+" } else if fixed { "-" } else { "" }, money(e.amount)), tone: if plus { "in" } else { "" }, ..Row::default() }
        .on(move || app.open(Sheet::Entry(Draft { edit: Some(id.clone()), ..Draft::default() }))).view()
}

#[component]
pub fn Nav() -> impl IntoView {
    let app = app();
    let link = move |path: &'static str, name: &'static str, class: &'static str, mine: fn(&Page) -> bool| view! {
        <a class=class href=format!("#/{path}") aria-current=move || app.page.with(mine).then_some("page")>{name}</a>
    };
    view! {
        <nav aria-label="Pages">
            {link("", "Month", "", |p| *p == Page::Month)}
            {link("plan", "Plan", "", |p| matches!(p, Page::Plan | Page::Person(_)))}
            <button class="plus" aria-label="Add" title="Add (N)" on:click=move |_| app.open(Sheet::Entry(Draft::default()))>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M3 12h18"/></svg>
            </button>
            {link("accounts", "Accounts", "wide", |p| matches!(p, Page::Accounts | Page::Account(_)))}
            {link("stats", "Stats", "", |p| matches!(p, Page::Stats | Page::StatsMonth(_)))}
            {link("me", "Me", "", |p| *p == Page::Me)}
        </nav>
    }
}

#[component]
pub fn ToastLine() -> impl IntoView {
    let app = app();
    view! {
        <div class="toast" role="status">
            {move || app.toast.get().map(|t| view! {
                <p>{t.text}
                    {t.undo.map(|before| view! {
                        <button class="text" on:click=move |_| { app.book.set(before.clone()); app.toast.set(None) }>"Undo"</button>
                    })}
                </p>
            })}
        </div>
    }
}

pub fn agreement_text() -> AnyView {
    w::AGREEMENT.map(|t| view! { <p>{t}</p> }).collect_view().into_any()
}

#[component]
pub fn Agreement() -> impl IntoView {
    let app = app();
    let read = RwSignal::new(false);
    view! {
        <main class="agreement">
            <h1>"Before you start"</h1>
            {agreement_text()}
            <label class="tick"><input type="checkbox" on:change=move |e| read.set(event_target_checked(&e))/>"I have read this and I agree"</label>
            <button class="main" disabled=move || !read.get() on:click=move |_| if read.get_untracked() { app.agree() }>"Continue"</button>
        </main>
    }
}

#[component]
fn Month() -> impl IntoView {
    let app = app();
    let is_today = move || app.day.get() == app.today.get();
    let new_user = move || app.book.with(|b| b.entries.is_empty());
    let under = move || {
        if !is_today() {
            let v = app.book.with(|b| b.day(app.day.get()));
            return view! {
                <p>{w::spent_of(v.everyday, v.allowance)}</p>
                <button class="text" on:click=move |_| app.day.set(app.today.get_untracked())>"Back to today"</button>
            }.into_any();
        }
        if new_user() {
            return view! { <button class="main" on:click=move |_| app.open(Sheet::Entry(Draft::default()))>"Add your first expense"</button> }.into_any();
        }
        let v = app.now.get();
        if v.danger() > 0 {
            let text = if v.spendable < 0 { w::over_have(-v.spendable) } else { w::short_bills(v.danger(), v.period.to) };
            return view! { <p class="over">{text}</p> }.into_any();
        }
        view! {
            <p>{w::per_day(v.allowance, v.period.to)}</p>
            <p>{w::left_today(v.left_today())}</p>
            {(v.days_left <= 5).then(|| view! { <p>"What you do not spend goes to next month."</p> })}
        }.into_any()
    };
    let list = move || {
        let day = app.day.get();
        app.book.with(|b| {
            let rows: Vec<_> = b.entries.iter().rev().filter(|e| e.date == day).map(|e| entry_row(b, e, None, false)).collect();
            section(if is_today() { "Today".into() } else { w::full_day(day) }, None, if is_today() { "Nothing today yet." } else { "Nothing on this day." }, rows)
        })
    };
    // A click on an empty place comes back to today.
    let beside = move |ev: web_sys::MouseEvent| {
        let on = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        if on.is_some_and(|e| e.closest("button, a, .ring").ok().flatten().is_none()) {
            app.day.set(app.today.get_untracked());
        }
    };
    view! {
        <div class="page month" on:click=beside>
            <h1 class="hidden">"Month"</h1>
            <div class="rose-side">
                <div class="top">
                    <p>{move || w::full_day(app.today.get())}</p>
                    <a href="#/accounts">{move || app.book.with(|b| w::in_accounts(b.total(app.today.get()), b.accounts.len()))}</a>
                </div>
                <Rose/>
                <div class="under">{under}</div>
                {move || is_today().then(questions)}
            </div>
            <div class="list-side">
                {move || (!(new_user() && is_today())).then(list)}
                <div class="wide">{plan(true)}</div>
            </div>
        </div>
    }
}

/// What the app needs to know today: planned items due, unusual expenses, money to set aside.
fn questions() -> AnyView {
    let app = app();
    let today = app.today.get();
    let waiting: Vec<_> = app.book.with(|b| b.occurrences(today)).into_iter().filter(|o| o.settled_on.is_none()).collect();
    let several = waiting.len() > 1;
    let all = waiting.clone();
    let items = waiting.into_iter().map(|o| {
        let (add, not, change) = (o.clone(), o.clone(), o.clone());
        view! {
            <div class="question">
                <p><bdi>{w::ask(&o.name, o.amount)}</bdi></p>
                {(o.due < today).then(|| view! { <p class="sub">{format!("Due {}", w::full_day(o.due))}</p> })}
                <div class="choices">
                    <button class="main" on:click=move |_| app.answer(&add, Some(add.amount))>"Add"</button>
                    <button on:click=move |_| app.answer(&not, None)>"Not this time"</button>
                    <button on:click=move |_| app.open(Sheet::ChangeAmount(change.clone()))>"Change amount"</button>
                </div>
            </div>
        }
    }).collect_view();
    let v = app.now.get();
    let first_day = today == v.period.from && !app.asked_unusual.get() && app.book.with(|b| !b.entries.is_empty());
    // Saving is filled first, then investing. Only what the bills leave.
    let can_save = v.save.left.min(v.reserved);
    let (usage, can, all_of) = if can_save > 0 { (Use::Save, can_save, v.save.left) } else { (Use::Invest, v.invest.left.min(v.reserved), v.invest.left) };
    let aside = (can > 0).then(|| app.book.with(|b| b.accounts.iter().find(|a| a.usage == usage).cloned())).map(|place| {
        let to = place.as_ref().map(|a| a.id.clone());
        let name = place.map_or(if usage == Use::Save { "savings".into() } else { "investments".into() }, |a| a.name);
        let text = if can < all_of { w::set_aside_part(can, all_of) } else { w::set_aside(can, &name) };
        view! {
            <div class="question">
                <p>{text}</p>
                <div class="choices"><button class="main" on:click=move |_| match &to {
                    Some(to) => app.open(Sheet::Entry(Draft { kind: Some(Kind::Move), amount: Some(can), to: Some(to.clone()), ..Draft::default() })),
                    None => app.open(Sheet::NewAccount),
                }>"Move"</button></div>
            </div>
        }
    });
    view! {
        {items}
        {several.then(|| view! { <div class="choices"><button on:click=move |_| for o in &all { app.answer(o, Some(o.amount)) }>"Add all"</button></div> })}
        {first_day.then(|| view! {
            <div class="question">
                <p>"Do you expect an expense this month that you do not usually have? For example a trip, a birthday, Eid."</p>
                <div class="choices">
                    <button class="main" on:click=move |_| app.open(Sheet::Planned(None))>"Yes, add it"</button>
                    <button on:click=move |_| app.asked_unusual.set(true)>"No"</button>
                </div>
            </div>
        })}
        {aside}
    }.into_any()
}

/// The Plan page. `short` is the part shown beside the rose on a computer.
fn plan(short: bool) -> impl Fn() -> AnyView {
    let app = app();
    move || {
        let (today, v) = (app.today.get(), app.now.get());
        let month = v.period;
        app.book.with(|b| {
            let coming = b.occurrences(today.add(45)).into_iter().filter(|o| o.settled_on.is_none() && o.made_on <= today)
                .filter(|o| !short || o.due <= month.to).take(8).map(|o| {
                    let rule = b.rules.iter().find(|r| r.id == o.rule).unwrap();
                    let days = o.due.0 - today.0;
                    let sub = format!("{}, {}", w::full_day(o.due), if days < 7 { w::in_days(days) } else { w::every(rule.unit, rule.every) });
                    Row { name: o.name.clone(), sub, amount: format!("{}{}", if o.income { "+" } else { "" }, money(o.amount)), tone: if o.income { "in" } else { "" }, ..Row::default() }
                        .on(move || app.open(Sheet::Planned(Some(o.clone())))).view()
                }).collect();
            let coming = section("Coming up", Some(("Add a planned item", Sheet::Planned(None))), "Add a bill or a subscription. The app asks you on its day.", coming);

            let name = w::month_name(month.from.ymd().1);
            let totals = b.totals(month);
            let budgets = b.budgets.iter().map(|x| {
                let spent = totals.categories.iter().find(|c| c.0 == x.category).map_or(0, |c| c.1);
                let waiting: Cents = b.occurrences(month.to).iter().filter(|o| !o.income && o.settled_on.is_none() && o.due >= month.from && o.category.as_deref() == Some(&x.category)).map(|o| o.amount).sum();
                let left = x.amount - spent - waiting;
                let id = x.category.clone();
                Row { name: category_name(b, Some(&x.category)), amount: w::left(left), tone: if left < 0 { "over" } else { "" }, line: Some(left as f64 / x.amount as f64), ..Row::default() }
                    .on(move || app.open(Sheet::Budget(Some(id.clone())))).view()
            }).collect();
            let budgets = section(format!("Budgets, {name}"), Some(("Add a budget", Sheet::Budget(None))), "Pick one to three categories to watch.", budgets);
            if short {
                return view! { {coming}{budgets} }.into_any();
            }

            let rate = b.rate(today);
            let share = |name: &str, pct: i64, a: Aside| (pct > 0 || a.target > 0).then(|| {
                Row { name: format!("{name} {pct}%"), amount: w::of(a.done, a.target), line: Some(if a.target > 0 { a.done as f64 / a.target as f64 } else { 0.0 }), ..Row::default() }
                    .on(move || app.open(Sheet::Rates)).view()
            });
            let mut saving: Vec<_> = [share("Save", rate.save, v.save), share("Invest", rate.invest, v.invest)].into_iter().flatten().collect();
            if saving.is_empty() {
                saving.push(Row { name: "Choose a percentage".into(), sub: "A share of each income, set aside on the day it comes in".into(), amount: "off".into(), ..Row::default() }.on(move || app.open(Sheet::Rates)).view());
            }
            let goals = b.goals.iter().map(|g| {
                let (x, id) = (b.goal(g, today), g.id.clone());
                let sub = match (x.each_month, g.date) { (Some(c), Some(d)) if c > 0 => w::each_month(c, d), _ => String::new() };
                Row { name: g.name.clone(), sub, amount: w::of(x.saved, g.target), line: Some(x.saved as f64 / g.target as f64), ..Row::default() }
                    .on(move || app.open(Sheet::Goal(Some(id.clone())))).view()
            }).collect();
            let people = b.people.iter().map(|p| {
                let (c, id) = (b.person(&p.id, today), p.id.clone());
                let sub = p.due.filter(|_| c != 0).map_or(String::new(), |d| format!("Pay back by {}", w::day_month(d)));
                Row { name: p.name.clone(), sub, amount: w::person(c), ..Row::default() }.on(move || app.go(&format!("people/{id}"))).view()
            }).collect();
            let lend = Sheet::Entry(Draft { kind: Some(Kind::Lent), ..Draft::default() });
            view! {
                {coming}
                {section("Saving", None, "", saving)}
                {section("Goals", Some(("Add a goal", Sheet::Goal(None))), "Add something you are saving for.", goals)}
                {budgets}
                {section("People", Some(("Add a debt", lend)), "Add money you lent or borrowed.", people)}
            }.into_any()
        })
    }
}

#[component]
fn Accounts() -> impl IntoView {
    let app = app();
    let body = move || app.book.with(|b| {
        let today = app.today.get();
        let group = |title: &'static str, usage: Use| {
            let rows: Vec<_> = b.accounts.iter().filter(|a| a.usage == usage).map(|a| {
                let (c, id) = (b.balance(&a.id, today), a.id.clone());
                let sub = if c < 0 { "Below zero. Open it to correct it.".into() } else { String::new() };
                Row { name: a.name.clone(), sub, amount: money(c), tone: if c < 0 { "over" } else { "" }, ..Row::default() }.on(move || app.go(&format!("accounts/{id}"))).view()
            }).collect();
            (!rows.is_empty()).then(|| section(title, None, "", rows))
        };
        view! {
            {group("Spend", Use::Spend)}
            {group("Save", Use::Save)}
            {group("Invest", Use::Invest)}
            {section("Together", None, "", vec![Row { name: "Net worth".into(), sub: "Your accounts, and what people owe each way".into(), amount: money(b.net_worth(today)), ..Row::default() }.view()])}
        }
    });
    view! {
        <div class="page narrow">
            <h1>"Accounts"</h1>
            {body}
            <div class="choices"><button on:click=move |_| app.open(Sheet::NewAccount)>"New account"</button></div>
        </div>
    }
}

#[component]
fn AccountPage(id: String) -> impl IntoView {
    let app = app();
    let body = move || app.book.with(|b| {
        let today = app.today.get();
        let Some(a) = b.account(&id).cloned() else { return view! { <p class="hint">"This account is not here any more."</p> }.into_any() };
        let value = b.balance(&id, today);
        let detail = match a.usage {
            Use::Invest => {
                let v = b.investing(&id, today);
                let sub = v.typed_on.map_or("Type a value to see the difference".into(), |d| format!("Typed on {}", w::day_month(d)));
                vec![
                    Row { name: "Put in".into(), amount: money(v.put_in), ..Row::default() }.view(),
                    Row { name: "Value now".into(), sub, amount: money(v.value), ..Row::default() }.view(),
                    Row { name: "Difference".into(), sub: v.percent.map_or(String::new(), w::since_start), amount: format!("{}{}", if v.difference > 0 { "+" } else { "" }, money(v.difference)), ..Row::default() }.view(),
                ]
            }
            Use::Save => b.goals.iter().filter(|g| g.account == id).map(|g| (g.name.clone(), b.goal(g, today).saved)).chain([("Not assigned".to_string(), b.not_assigned(&id, today))])
                .map(|(name, c)| Row { name, amount: money(c), ..Row::default() }.view()).collect(),
            Use::Spend => vec![],
        };
        let mut mine: Vec<_> = b.entries.iter().filter(|e| effect(e, &id) != 0 && e.date <= today).collect();
        mine.sort_by_key(|e| std::cmp::Reverse(e.date));
        let rows = mine.into_iter().take(60).map(|e| entry_row(b, e, Some(&id), true)).collect();
        let (from, count) = (id.clone(), id.clone());
        let spend = a.usage == Use::Spend;
        let other = b.accounts.iter().find(|x| x.id != id && (x.usage == Use::Spend) != spend).map(|x| x.id.clone());
        let move_it = Draft { kind: Some(Kind::Move), account: if spend { Some(from.clone()) } else { other.clone() }, to: if spend { other } else { Some(from) }, ..Draft::default() };
        view! {
            <h1><bdi>{a.name}</bdi></h1>
            <p class="figure" class:over=value < 0>{money(value)}</p>
            <div class="choices">
                <button class="main" on:click=move |_| app.open(Sheet::Entry(move_it.clone()))>"Move money"</button>
                <button on:click=move |_| app.open(Sheet::Count(count.clone()))>{if a.usage == Use::Invest { "Type the value today" } else if a.id == "cash" { "Count your cash" } else { "Correct the amount" }}</button>
            </div>
            {(!detail.is_empty()).then(|| section(if a.usage == Use::Invest { "Since the start" } else { "Inside" }, None, "", detail))}
            {section("Entries", None, "Nothing here yet.", rows)}
        }.into_any()
    });
    view! { <div class="page narrow"><a class="back" href="#/accounts">"Accounts"</a>{body}</div> }
}

#[component]
fn PersonPage(id: String) -> impl IntoView {
    let app = app();
    let body = move || app.book.with(|b| {
        let today = app.today.get();
        let Some(p) = b.people.iter().find(|p| p.id == id).cloned() else { return view! { <p class="hint">"Nobody here."</p> }.into_any() };
        let c = b.person(&id, today);
        let rows = b.entries.iter().rev().filter(|e| e.person.as_deref() == Some(&id)).map(|e| {
            let id = e.id.clone();
            Row { name: w::kind(e.kind).into(), sub: w::day_month(e.date), amount: format!("{}{}", if e.kind.comes_in() { "+" } else { "" }, money(e.amount)), tone: if e.kind.comes_in() { "in" } else { "" }, ..Row::default() }
                .on(move || app.open(Sheet::Entry(Draft { edit: Some(id.clone()), ..Draft::default() }))).view()
        }).collect();
        let choice = |kind: Kind, text: &'static str, amount: Option<Cents>, main: bool| {
            let d = Draft { kind: Some(kind), amount, person: Some(p.name.clone()), ..Draft::default() };
            view! { <button class:main=main on:click=move |_| app.open(Sheet::Entry(d.clone()))>{text}</button> }
        };
        let choices = if c < 0 { (choice(Kind::PaidBack, "I paid back", Some(-c), true), choice(Kind::Borrowed, "I borrowed more", None, false)) }
            else if c > 0 { (choice(Kind::GotBack, "They paid me back", Some(c), true), choice(Kind::Lent, "I lent more", None, false)) }
            else { (choice(Kind::Lent, "I lent", None, false), choice(Kind::Borrowed, "I borrowed", None, false)) };
        view! {
            <h1><bdi>{p.name.clone()}</bdi></h1>
            <p class="figure">{w::person(c)}</p>
            {p.due.filter(|_| c != 0).map(|d| view! { <p class="sub">{format!("Pay back by {}", w::day_month(d))}</p> })}
            <div class="choices">{choices}</div>
            {section("History", None, "", rows)}
        }.into_any()
    });
    view! { <div class="page narrow"><a class="back" href="#/plan">"Plan"</a>{body}</div> }
}

/// Income, expenses, the month before, and the ranked categories.
fn month_numbers(b: &Book, p: Period, today: Day) -> AnyView {
    let to = p.to.min(today);
    let before = p.from.add(-1).period(b.start_day);
    let known = b.first_day().is_some_and(|f| f <= before.to);
    let (now, old) = (b.totals(Period { from: p.from, to }), b.totals(before));
    let name = w::month_name(before.from.ymd().1);
    let compare = |c: Cents| if known { format!("{name}: {}", money(c)) } else { String::new() };
    let top = now.categories.first().map_or(1, |c| c.1).max(1);
    let mut rows: Vec<_> = now.categories.iter().map(|(id, c)| {
        let was = old.categories.iter().find(|x| x.0 == *id).map_or(0, |x| x.1);
        Row { name: category_name(b, Some(id)), sub: compare(was), amount: money(*c), line: Some(*c as f64 / top as f64), ..Row::default() }.view()
    }).collect();
    if now.not_recorded > 0 {
        rows.push(Row { name: "Not recorded".into(), amount: money(now.not_recorded), ..Row::default() }.view());
    }
    view! {
        {section(format!("{}, in and out", w::month_name(p.from.ymd().1)), None, "", vec![
            Row { name: "Income".into(), sub: compare(old.income), amount: money(now.income), ..Row::default() }.view(),
            Row { name: "Expenses".into(), sub: compare(old.expenses), amount: money(now.expenses), ..Row::default() }.view(),
        ])}
        {section("Categories", None, "Nothing to show yet. Add your first expense.", rows)}
    }.into_any()
}

#[component]
fn Stats() -> impl IntoView {
    let app = app();
    let body = move || app.book.with(|b| {
        let today = app.today.get();
        let now = today.period(b.start_day);
        let year = now.from.ymd().0;
        let first = b.first_day();
        let months: Vec<_> = (1..=12).map(|m| {
            let from = Day::new(year, m, b.start_day);
            (m, from, b.petals(from, today))
        }).collect();
        let under = months.iter().flat_map(|m| &m.2).filter(|k| k.is_some_and(|k| k >= 0.0)).count();
        let roses = months.into_iter().map(|(m, from, kept)| {
            let good = kept.iter().filter(|k| k.is_some_and(|k| k >= 0.0)).count();
            let has = kept.iter().any(Option::is_some);
            let kept = Signal::stored(kept);
            view! {
                <button class="small-rose" disabled=!has aria-label=format!("{}, {}", w::month_name(m), w::under(good)) on:click=move |_| app.go(&format!("stats/{from}"))>
                    <RoseImage kept month=m/><span>{w::short_month(m)}</span>
                </button>
            }
        }).collect_view();
        let guess = first.map(|_| match b.forecast(today) {
            Forecast::Wait(n) => view! { <p class="say">{w::more_days(n)}</p> }.into_any(),
            Forecast::Ready { per_day, low, high, lowest, .. } => view! {
                <p class="say">{w::between(low, high)}</p>
                <p class="sub">{format!("You spend about {} a day.", whole(per_day))}</p>
                {lowest.map(|d| view! { <p class="over">{format!("You may run out around {}.", w::day_month(d))}</p> })}
            }.into_any(),
        });
        view! {
            <div class="title"><h1>{year}</h1><p>{w::under(under)}</p></div>
            {guess}
            <div class="columns stats"><div class="roses">{roses}</div><div>{month_numbers(b, now, today)}</div></div>
        }
    });
    view! { <div class="page"><h1 class="hidden">"Stats"</h1>{body}</div> }
}

#[component]
fn StatsMonth(day: Day) -> impl IntoView {
    let app = app();
    let body = move || app.book.with(|b| {
        let today = app.today.get();
        let p = day.period(b.start_day);
        let kept = b.petals(day, today);
        let good = kept.iter().filter(|k| k.is_some_and(|k| k >= 0.0)).count();
        let m = p.from.ymd().1;
        view! {
            <div class="title"><h1>{w::month_name(m)}</h1><p>{w::under(good)}</p></div>
            <div class="columns stats"><div class="rose still"><RoseImage kept=Signal::stored(kept) month=m big=true/></div><div>{month_numbers(b, p, today)}</div></div>
        }
    });
    view! { <div class="page"><a class="back" href="#/stats">"Stats"</a>{body}</div> }
}

#[component]
fn Me() -> impl IntoView {
    let app = app();
    let choice = move |n: u32, text: &'static str| view! {
        <button aria-pressed=move || (app.reminder.get() == n).to_string() on:click=move |_| app.reminder.set(n)>{text}</button>
    };
    view! {
        <div class="page narrow">
            <h1>"Me"</h1>
            <section>
                <div class="head"><h2>"Remind me before a bill"</h2></div>
                <div class="choices">{choice(1, "1 day before")}{choice(2, "2 days before")}{choice(0, "Off")}</div>
            </section>
            {move || section("More", None, "", vec![
                Row { name: "Accounts".into(), ..Row::default() }.on(move || app.go("accounts")).view(),
                Row { name: "Quick buttons".into(), ..Row::default() }.on(move || app.open(Sheet::Quick)).view(),
                Row { name: "The agreement".into(), sub: app.agreed.get().map_or(String::new(), |d| format!("You agreed on {}", w::day_month(d))), ..Row::default() }.on(move || app.open(Sheet::Agreement)).view(),
            ])}
            <section>
                <div class="head"><h2>"Preview only"</h2></div>
                <p class="hint">"These are sample numbers. What you add here is not kept. Devices, backup, reports and password come in the next steps."</p>
                {Sample::ALL.map(|(s, _, name)| view! {
                    <button class="row" aria-pressed=move || (app.sample.get() == s).to_string() on:click=move |_| app.load(s)><span class="what"><span class="name">{name}</span></span></button>
                }).collect_view()}
            </section>
        </div>
    }
}
