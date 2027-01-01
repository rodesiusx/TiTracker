use crate::app::{Draft, Extra, Page, Sheet, app};
use crate::rose::{Rose, RoseImage};
use crate::sample::Sample;
use crate::sheets::{field, pick};
use crate::words as w;
use leptos::prelude::*;
use money::*;
use wasm_bindgen::JsCast;

pub fn page(p: Page) -> AnyView {
    match p {
        Page::Today => view! { <Today/> }.into_any(),
        Page::Bills => view! { <Bills/> }.into_any(),
        Page::Accounts => view! { <Accounts/> }.into_any(),
        Page::Account(id) => view! { <AccountPage id/> }.into_any(),
        Page::Person(id) => view! { <PersonPage id/> }.into_any(),
        Page::More => view! { <More/> }.into_any(),
        Page::Reports => under_more(w::REPORTS, view! { <p class="hint">{w::LATER_REPORTS}</p> }.into_any()),
        Page::Months => under_more(w::YOUR_MONTHS, view! { <Months/> }.into_any()),
        Page::Extras => under_more(w::EXTRAS, view! { <Extras/> }.into_any()),
        Page::Extra(e) => extra_page(e),
        Page::Settings => under_more(w::SETTINGS, view! { <Settings/> }.into_any()),
        Page::Search => under_more(w::SEARCH, view! { <Search/> }.into_any()),
        Page::Examples => under_more(w::EXAMPLES, view! { <Examples/> }.into_any()),
    }
}

fn under_more(title: &'static str, body: AnyView) -> AnyView {
    view! { <div class="page"><a class="back" href="#/more">{w::MORE}</a><h1>{title}</h1>{body}</div> }.into_any()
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
        // A sentence around an Arabic name still reads from the left.
        let dir = if self.name.contains('\u{2068}') { "ltr" } else { "auto" };
        let inside = view! {
            <span class="what">
                <bdi class="name" dir=dir>{self.name}</bdi>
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

fn section(title: &str, rows: Vec<AnyView>) -> AnyView {
    (!rows.is_empty()).then(|| view! { <section><h2>{title.to_string()}</h2>{rows}</section> }).into_any()
}
/// One big number with its meaning under it.
fn figure(number: String, meaning: String, over: bool) -> AnyView {
    view! { <p class="figure" class:over=over><strong>{number}</strong><span>{meaning}</span></p> }.into_any()
}
/// The one main button of a page.
fn wide(text: &'static str, s: Sheet) -> AnyView {
    let app = app();
    view! { <button class="main full" on:click=move |_| app.open(s.clone())>{text}</button> }.into_any()
}

fn category_name(b: &Book, id: Option<&str>) -> String {
    b.categories.iter().find(|c| Some(c.id.as_str()) == id).map_or(w::OTHER.into(), |c| c.name.clone())
}
fn account_name(b: &Book, id: &str) -> String {
    b.account(id).map_or(String::new(), |a| a.name.clone())
}

/// `inside` is the account whose page shows the row, so a move gets the right sign.
fn entry_row(b: &Book, e: &Entry, inside: Option<&str>) -> AnyView {
    let app = app();
    let person = e.person.as_deref().and_then(|p| b.people.iter().find(|x| x.id == p)).map(|p| p.name.clone());
    let to = e.to.as_deref().unwrap_or("");
    let (name, sub) = match e.kind {
        Kind::Expense => (e.name.clone(), category_name(b, e.category.as_deref())),
        Kind::Income => (e.name.clone(), w::INCOME.into()),
        Kind::Move => (w::move_between(&account_name(b, &e.account), &account_name(b, to)),
            e.goal.as_deref().and_then(|g| b.goals.iter().find(|x| x.id == g)).map_or(w::MOVE.into(), |g| w::move_for(&g.name))),
        k if k.is_debt() => (person.unwrap_or_default(), w::kind(k).into()),
        k => {
            let first = k == Kind::FixUp && b.entries.iter().find(|x| x.account == e.account).is_some_and(|x| x.id == e.id) && b.account(&e.account).is_some_and(|a| a.opening == 0);
            (if first { w::STARTED_WITH } else { w::kind(k) }.into(), account_name(b, &e.account))
        }
    };
    let sub = if inside.is_some() { w::past_day(e.date, app.today.get_untracked()) } else { sub };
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
    let link = move |path: &'static str, name: &'static str, mine: fn(&Page) -> bool| view! {
        <a href=format!("#/{path}") aria-current=move || app.page.with(mine).then_some("page")>{name}</a>
    };
    view! {
        <nav aria-label=w::PAGES>
            {link("", w::TODAY, |p| *p == Page::Today)}
            {link("bills", w::BILLS, |p| *p == Page::Bills)}
            <button class="plus" aria-label=w::ADD title=format!("{} (N)", w::ADD) on:click=move |_| app.open(Sheet::Entry(Draft::default()))>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M3 12h18"/></svg>
            </button>
            {link("accounts", w::ACCOUNTS, |p| matches!(p, Page::Accounts | Page::Account(_) | Page::Person(_)))}
            {link("more", w::MORE, |p| !matches!(p, Page::Today | Page::Bills | Page::Accounts | Page::Account(_) | Page::Person(_)))}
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
                        <button class="text" on:click=move |_| { app.book.set(before.clone()); app.toast.set(None) }>{w::UNDO}</button>
                    })}
                </p>
            })}
        </div>
    }
}

pub fn agreement_text() -> AnyView {
    w::AGREEMENT.map(|t| view! { <p>{t}</p> }).collect_view().into_any()
}

/// The file did not open. Nothing else shows, so nothing can be written over it.
#[component]
pub fn NotOpen(why: String) -> impl IntoView {
    view! { <main class="agreement"><h1>{w::NOT_OPEN}</h1><p>{w::NOT_OPEN_MORE}</p><p class="sub">{why}</p></main> }
}

#[component]
pub fn Agreement() -> impl IntoView {
    let app = app();
    let read = RwSignal::new(false);
    view! {
        <main class="agreement">
            <h1>{w::BEFORE}</h1>
            {agreement_text()}
            <label class="tick"><input type="checkbox" on:change=move |e| read.set(event_target_checked(&e))/>{w::AGREE}</label>
            <button class="main full" disabled=move || !read.get() on:click=move |_| if read.get_untracked() { app.agreed.set(Some(crate::device::today())) }>{w::CONTINUE}</button>
        </main>
    }
}

// ---- Today: how much can I spend today? ----

#[component]
fn Today() -> impl IntoView {
    let app = app();
    let is_today = Memo::new(move |_| app.day.get() == app.today.get());
    let new_user = Memo::new(move |_| app.view.with(|b| b.entries.is_empty()));
    let title = move || match app.now.get().danger() {
        _ if !is_today.get() => w::full_day(app.day.get()),
        0 => w::CAN_SPEND.into(),
        _ => w::ARE_MISSING.into(),
    };
    let back = move |_| app.day.set(app.today.get_untracked());
    let under = move || {
        if !is_today.get() {
            let v = app.view.with(|b| b.day(app.day.get()));
            return view! { <p>{w::that_day(v.allowance)}</p><button class="main full" on:click=back>{w::BACK_TO_TODAY}</button> }.into_any();
        }
        if new_user.get() {
            return view! {
                {wide(w::FIRST_EXPENSE, Sheet::Entry(Draft::default()))}
                <button class="text else" on:click=move |_| app.open(Sheet::Count("cash".into()))>{w::TYPE_CASH}</button>
            }.into_any();
        }
        let v = app.now.get();
        let line = if v.danger() > 0 {
            let text = if v.spendable < 0 { w::over_have(-v.spendable) } else { w::short_bills(v.danger(), v.period.to) };
            view! { <p class="over">{text}</p> }.into_any()
        } else {
            view! {
                {(v.left_today() < 0).then(|| view! { <p>{w::over_today(-v.left_today())}</p> })}
                <p>{w::left_until(v.free, v.period.to)}</p>
            }.into_any()
        };
        view! {
            {(!app.knows_rose.get()).then(|| view! { <div class="tip"><p>{w::ROSE}</p><button class="text" on:click=move |_| app.knows_rose.set(true)>{w::CLOSE}</button></div> })}
            {line}
            {question()}
            {wide(w::ADD_EXPENSE, Sheet::Entry(Draft::default()))}
        }.into_any()
    };
    let list = move || {
        let day = app.day.get();
        app.view.with(|b| {
            let rows: Vec<_> = b.entries.iter().rev().filter(|e| e.date == day).map(|e| entry_row(b, e, None)).collect();
            if rows.is_empty() {
                let text = if is_today.get() { w::NOTHING_TODAY } else { w::NOTHING_THAT_DAY };
                return view! { <p class="hint">{text}</p> }.into_any();
            }
            rows.into_any()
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
        <div class="page today" on:click=beside>
            <div class="rose-side">
                <h1>{title}</h1>
                <Rose/>
                <div class="under">{under}</div>
            </div>
            <div class="list-side">{move || (!(new_user.get() && is_today.get())).then(list)}</div>
        </div>
    }
}

/// The one question of the moment: a bill that is due, then an unusual expense, then money to set aside.
fn question() -> AnyView {
    let app = app();
    let today = app.today.get();
    if let Some(o) = app.view.with(|b| b.occurrences(today)).into_iter().find(|o| o.settled_on.is_none()) {
        let (add, not, change) = (o.clone(), o.clone(), o.clone());
        return view! {
            <div class="question">
                <p>{w::ask(&o.name, o.amount)}</p>
                {(o.due < today).then(|| view! { <p class="sub">{w::was_due(o.due)}</p> })}
                <div class="choices">
                    <button class="main" on:click=move |_| app.answer(&add, Some(add.amount))>{w::ADD}</button>
                    <button on:click=move |_| app.answer(&not, None)>{w::NOT_THIS_TIME}</button>
                    <button on:click=move |_| app.open(Sheet::ChangeAmount(change.clone()))>{w::CHANGE_AMOUNT}</button>
                </div>
            </div>
        }.into_any();
    }
    let v = app.now.get();
    if app.has(Extra::Forecast) && today == v.period.from && !app.asked_unusual.get() {
        return view! {
            <div class="question">
                <p>{w::UNUSUAL}</p>
                <div class="choices">
                    <button class="main" on:click=move |_| app.open(Sheet::Planned(None))>{w::YES_ADD}</button>
                    <button on:click=move |_| app.asked_unusual.set(true)>{w::NO}</button>
                </div>
            </div>
        }.into_any();
    }
    // Saving is filled first, then investing. Only what the bills leave.
    let can_save = v.save.left.min(v.reserved);
    let (usage, can, all) = if can_save > 0 { (Use::Save, can_save, v.save.left) } else { (Use::Invest, v.invest.left.min(v.reserved), v.invest.left) };
    (can > 0 && !app.not_now.get()).then(|| {
        let place = app.view.with(|b| b.accounts.iter().find(|a| a.usage == usage).cloned());
        view! {
            <div class="question">
                <p>{w::set_aside(can, all, place.as_ref().map(|a| a.name.as_str()), usage)}</p>
                <div class="choices">
                    {move_button(can, usage, place.map(|a| a.id))}
                    <button on:click=move |_| app.not_now.set(true)>{w::NOT_NOW}</button>
                </div>
            </div>
        }
    }).into_any()
}

/// Opens the move, already filled in. Without an account for it, makes one first.
fn move_button(amount: Cents, usage: Use, to: Option<String>) -> AnyView {
    let app = app();
    view! {
        <button class="main" on:click=move |_| app.open(match &to {
            Some(to) => Sheet::Entry(Draft { kind: Some(Kind::Move), amount: Some(amount), to: Some(to.clone()), ..Draft::default() }),
            None => Sheet::NewAccount(usage),
        })>{w::MOVE}</button>
    }.into_any()
}

// ---- Bills: what is coming? ----

#[component]
fn Bills() -> impl IntoView {
    let app = app();
    let list = move || app.view.with(|b| {
        let today = app.today.get();
        // What waits for an answer, and the next day of each bill.
        let mut seen: Vec<String> = vec![];
        let rows: Vec<_> = b.occurrences(today.add(370)).into_iter().filter(|o| {
            let new = o.settled_on.is_none() && (o.due <= today || !seen.contains(&o.rule));
            if new {
                seen.push(o.rule.clone());
            }
            new
        }).map(|o| {
            Row { name: o.name.clone(), sub: w::due(o.due, today), amount: format!("{}{}", if o.income { "+" } else { "" }, money(o.amount)), tone: if o.income { "in" } else { "" }, ..Row::default() }
                .on(move || app.open(Sheet::Planned(Some(o.clone())))).view()
        }).collect();
        if rows.is_empty() { view! { <p class="hint">{w::NO_BILLS}</p> }.into_any() } else { rows.into_any() }
    });
    view! { <div class="page"><h1>{w::BILLS}</h1><div class="list">{list}</div>{wide(w::ADD_BILL, Sheet::Planned(None))}</div> }
}

// ---- Accounts: where is my money? ----

#[component]
fn Accounts() -> impl IntoView {
    let app = app();
    let body = move || app.view.with(|b| {
        let today = app.today.get();
        let row = |a: &Account| {
            let (c, id) = (b.balance(&a.id, today), a.id.clone());
            let sub = match a.usage {
                _ if c < 0 => w::BELOW_ZERO,
                Use::Spend => "",
                Use::Save => w::FOR_SAVING,
                Use::Invest => w::FOR_INVESTING,
            };
            Row { name: a.name.clone(), sub: sub.into(), amount: money(c), tone: if c < 0 { "over" } else { "" }, ..Row::default() }.on(move || app.go(&format!("accounts/{id}"))).view()
        };
        let (hidden, shown): (Vec<_>, Vec<_>) = b.accounts.iter().partition(|a| a.archived);
        let (rows, hidden) = (shown.into_iter().map(row).collect_view(), hidden.into_iter().map(row).collect());
        let people = b.people.iter().filter_map(|p| {
            let (c, id) = (b.person(&p.id, today), p.id.clone());
            let sub = p.due.map_or(String::new(), w::pay_back_by);
            (c != 0).then(|| Row { name: w::debt(&p.name, c), sub, amount: money(c.abs()), ..Row::default() }.on(move || app.go(&format!("people/{id}"))).view())
        }).collect();
        let total = b.total(today);
        view! { {figure(whole(total), w::IN_ALL.into(), total < 0)}<div class="list">{rows}</div>{section(w::PEOPLE, people)}{section(w::HIDDEN, hidden)} }
    });
    view! {
        <div class="page">
            <h1>{w::ACCOUNTS}</h1>
            {body}
            <div class="choices"><button on:click=move |_| app.open(Sheet::NewAccount(Use::Spend))>{w::NEW_ACCOUNT}</button></div>
        </div>
    }
}

#[component]
fn AccountPage(id: String) -> impl IntoView {
    let app = app();
    let body = move || app.view.with(|b| {
        let today = app.today.get();
        let Some(a) = b.account(&id).cloned() else { return view! { <p class="hint">{w::NO_ACCOUNT}</p> }.into_any() };
        let value = b.balance(&id, today);
        let detail = match a.usage {
            Use::Invest => {
                let v = b.investing(&id, today);
                vec![
                    Row { name: w::PUT_IN.into(), amount: money(v.put_in), ..Row::default() }.view(),
                    Row { name: w::VALUE_NOW.into(), sub: v.typed_on.map_or(String::new(), w::typed_on), amount: money(v.value), ..Row::default() }.view(),
                    Row { name: w::DIFFERENCE.into(), sub: v.percent.map_or(String::new(), w::since_start), amount: format!("{}{}", if v.difference > 0 { "+" } else { "" }, money(v.difference)), ..Row::default() }.view(),
                ]
            }
            Use::Save if app.has(Extra::Goals) => b.goals.iter().filter(|g| g.account == id).map(|g| (g.name.clone(), b.goal(g, today).saved))
                .chain([(w::NOT_ASSIGNED.to_string(), b.not_assigned(&id, today))])
                .map(|(name, c)| Row { name, amount: money(c), ..Row::default() }.view()).collect(),
            _ => vec![],
        };
        let mut mine: Vec<_> = b.entries.iter().filter(|e| effect(e, &id) != 0 && e.date <= today).collect();
        mine.sort_by_key(|e| std::cmp::Reverse(e.date));
        let rows: Vec<_> = mine.into_iter().take(100).map(|e| entry_row(b, e, Some(&id))).collect();
        let spend = a.usage == Use::Spend;
        let other = b.accounts.iter().filter(|x| x.id != id && !x.archived).min_by_key(|x| (x.usage == Use::Spend) == spend).map(|x| x.id.clone());
        let move_it = other.map(|other| {
            let (from, to) = if spend { (id.clone(), other) } else { (other, id.clone()) };
            Draft { kind: Some(Kind::Move), account: Some(from), to: Some(to), ..Draft::default() }
        });
        let (count, edit) = (id.clone(), id.clone());
        let hidden = a.archived.then(|| view! { <p class="sub">{w::IS_HIDDEN}</p> });
        let nothing = rows.is_empty().then(|| view! { <p class="hint">{w::NO_ENTRIES}</p> });
        view! {
            <h1><bdi>{a.name}</bdi></h1>
            {figure(money(value), w::DIRHAMS.into(), value < 0)}
            <div class="choices">
                {move_it.map(|d| view! { <button class="main" on:click=move |_| app.open(Sheet::Entry(d.clone()))>{w::MOVE_MONEY}</button> })}
                <button on:click=move |_| app.open(Sheet::Count(count.clone()))>{if a.usage == Use::Invest { w::TYPE_VALUE } else if a.id == "cash" { w::COUNT_CASH } else { w::CORRECT }}</button>
                <button on:click=move |_| app.open(Sheet::EditAccount(edit.clone()))>{w::EDIT_ACCOUNT}</button>
            </div>
            {hidden}
            <div class="list">{detail}</div>
            {section(w::ENTRIES, rows)}
            {nothing}
        }.into_any()
    });
    view! { <div class="page"><a class="back" href="#/accounts">{w::ACCOUNTS}</a>{body}</div> }
}

#[component]
fn PersonPage(id: String) -> impl IntoView {
    let app = app();
    let body = move || app.view.with(|b| {
        let today = app.today.get();
        let Some(p) = b.people.iter().find(|p| p.id == id).cloned() else { return view! { <p class="hint">{w::NO_PERSON}</p> }.into_any() };
        let c = b.person(&id, today);
        let rows = b.entries.iter().rev().filter(|e| e.person.as_deref() == Some(&id)).map(|e| {
            let id = e.id.clone();
            Row { name: w::kind(e.kind).into(), sub: w::past_day(e.date, today), amount: money(e.amount), ..Row::default() }
                .on(move || app.open(Sheet::Entry(Draft { edit: Some(id.clone()), ..Draft::default() }))).view()
        }).collect();
        let choice = |kind: Kind, text: &'static str, amount: Option<Cents>, main: bool| {
            let d = Draft { kind: Some(kind), amount, person: Some(p.name.clone()), ..Draft::default() };
            view! { <button class:main=main on:click=move |_| app.open(Sheet::Entry(d.clone()))>{text}</button> }
        };
        let choices = if c < 0 { (choice(Kind::PaidBack, w::I_PAID, Some(-c), true), choice(Kind::Borrowed, w::BORROWED_MORE, None, false)) }
            else if c > 0 { (choice(Kind::GotBack, w::THEY_PAID, Some(c), true), choice(Kind::Lent, w::LENT_MORE, None, false)) }
            else { (choice(Kind::Lent, w::I_LENT, None, false), choice(Kind::Borrowed, w::I_BORROWED, None, false)) };
        view! {
            <h1><bdi>{p.name.clone()}</bdi></h1>
            {figure(money(c.abs()), w::owes(c).into(), false)}
            {p.due.filter(|_| c != 0).map(|d| view! { <p class="sub">{w::pay_back_by(d)}</p> })}
            <div class="choices">{choices}</div>
            {section(w::HISTORY, rows)}
        }.into_any()
    });
    view! { <div class="page"><a class="back" href="#/accounts">{w::ACCOUNTS}</a>{body}</div> }
}

// ---- More ----

#[component]
fn More() -> impl IntoView {
    let app = app();
    let row = move |name: &'static str, path: &'static str| view! {
        <a class="row" href=format!("#/more/{path}")><span class="what"><span class="name">{name}</span></span></a>
    };
    view! {
        <div class="page">
            <h1>{w::MORE}</h1>
            <div class="list">
                {row(w::SEARCH, "search")}
                {row(w::REPORTS, "reports")}
                {row(w::YOUR_MONTHS, "months")}
                {move || Extra::ALL.into_iter().filter(|e| app.has(e.0)).map(|(_, path, (name, _))| row(name, path)).collect_view()}
                {row(w::EXTRAS, "extras")}
                {row(w::SETTINGS, "settings")}
                {app.sample.get_untracked().map(|_| row(w::EXAMPLES, "examples"))}
            </div>
        </div>
    }
}

#[component]
fn Extras() -> impl IntoView {
    let app = app();
    view! {
        <p class="hint">{w::EXTRAS_ARE}</p>
        <div class="list">{Extra::ALL.map(|(e, _, (name, does))| view! {
            <button class="row" role="switch" aria-checked=move || app.has(e).to_string() on:click=move |_| app.switch(e)>
                <span class="what"><span class="name">{name}</span><span class="sub">{does}</span></span>
                <i class="switch"></i>
            </button>
        }).collect_view()}</div>
    }
}

fn extra_page(e: Extra) -> AnyView {
    let (_, _, (title, does)) = Extra::ALL.into_iter().find(|x| x.0 == e).unwrap();
    under_more(title, view! {
        <p class="hint">{does}</p>
        {match e {
            Extra::Saving => set_aside_page(Use::Save),
            Extra::Investing => set_aside_page(Use::Invest),
            Extra::Goals => view! { <div class="list">{goals}</div>{wide(w::ADD_GOAL, Sheet::Goal(None))} }.into_any(),
            Extra::Budgets => view! { <div class="list">{budgets}</div>{wide(w::ADD_BUDGET, Sheet::Budget(None))} }.into_any(),
            Extra::Forecast => forecast.into_any(),
        }}
    }.into_any())
}

fn set_aside_page(usage: Use) -> AnyView {
    let app = app();
    let saving = usage == Use::Save;
    let pct = Memo::new(move |_| app.book.with(|b| { let r = b.rate(app.today.get()); if saving { r.save } else { r.invest } }));
    let wrong = RwSignal::new("");
    let set = move |n: i64| {
        let from = app.today.get_untracked();
        let r = app.book.with_untracked(|b| b.rate(from));
        let new = if saving { Rate { from, save: n, ..r } } else { Rate { from, invest: n, ..r } };
        if new.save + new.invest > 100 {
            return wrong.set(w::AT_MOST_100);
        }
        wrong.set("");
        app.change(w::SAVED, move |b| {
            b.rates.retain(|r| r.from != from);
            b.rates.push(new);
        });
    };
    let other = move |e| match event_target_value(&e).trim().parse::<i64>() {
        Ok(n) if (0..=100).contains(&n) => set(n),
        _ => wrong.set(w::NEED_0_100),
    };
    let now = move || {
        let v = app.now.get();
        let a = if saving { v.save } else { v.invest };
        let place = app.view.with(|b| b.accounts.iter().find(|a| a.usage == usage).cloned());
        if place.is_none() {
            return view! { <p class="hint">{w::NO_SAVINGS}</p><div class="choices"><button class="main" on:click=move |_| app.open(Sheet::NewAccount(usage))>{w::NEW_ACCOUNT}</button></div> }.into_any();
        }
        if pct.get() > 0 && a.target == 0 {
            return view! { <p>{w::NEXT_INCOME}</p> }.into_any();
        }
        (pct.get() > 0).then(|| view! {
            {figure(whole(a.left), w::LEFT_TO_SET_ASIDE.into(), false)}
            <p class="sub">{w::done_of(a.done, a.target)}</p>
            {(a.left > 0).then(|| view! { <div class="choices">{move_button(a.left, usage, place.map(|a| a.id))}</div> })}
        }).into_any()
    };
    view! {
        {now}
        <section>
            <h2>{w::HOW_MUCH_ASIDE}</h2>
            <div class="choices">{[0, 5, 10, 20].map(|n| view! { <button aria-pressed=move || (pct.get() == n).to_string() on:click=move |_| set(n)>{if n == 0 { w::OFF.into() } else { format!("{n}%") }}</button> }).collect_view()}</div>
            <label class="field small"><span>{w::ANOTHER}</span><input type="text" inputmode="numeric" autocomplete="off" prop:value=move || pct.get().to_string() on:change=other/></label>
            <p class="over" role="alert">{move || wrong.get()}</p>
        </section>
    }.into_any()
}

fn goals() -> AnyView {
    let app = app();
    let today = app.today.get();
    app.view.with(|b| b.goals.iter().map(|g| {
        let (x, id) = (b.goal(g, today), g.id.clone());
        let sub = match (x.each_month, g.date) { (Some(c), Some(d)) if c > 0 => w::each_month(c, d), _ => String::new() };
        Row { name: g.name.clone(), sub, amount: w::of(x.saved, g.target), line: Some(x.saved as f64 / g.target as f64), ..Row::default() }
            .on(move || app.open(Sheet::Goal(Some(id.clone())))).view()
    }).collect_view()).into_any()
}

fn budgets() -> AnyView {
    let app = app();
    let month = app.now.get().period;
    app.view.with(|b| {
        let totals = b.totals(month);
        b.budgets.iter().map(|x| {
            let spent = totals.categories.iter().find(|c| c.0 == x.category).map_or(0, |c| c.1);
            let waiting: Cents = b.occurrences(month.to).iter().filter(|o| !o.income && o.settled_on.is_none() && o.due >= month.from && o.category.as_deref() == Some(&x.category)).map(|o| o.amount).sum();
            let (left, id) = (x.amount - spent - waiting, x.category.clone());
            Row { name: category_name(b, Some(&x.category)), amount: w::left(left), tone: if left < 0 { "over" } else { "" }, line: Some(left as f64 / x.amount as f64), ..Row::default() }
                .on(move || app.open(Sheet::Budget(Some(id.clone())))).view()
        }).collect_view()
    }).into_any()
}

fn forecast() -> AnyView {
    let app = app();
    let (today, to) = (app.today.get(), app.now.get().period.to);
    match app.view.with(|b| if b.first_day().is_some() { b.forecast(today) } else { Forecast::Wait(14) }) {
        Forecast::Wait(n) => view! { <p>{w::more_days(n)}</p> }.into_any(),
        Forecast::Ready { per_day, low, high, lowest, .. } => view! {
            <p>{w::guess_for(to)}</p>
            {figure(w::between(low, high), w::DIRHAMS.into(), false)}
            <p class="sub">{w::about_a_day(per_day)}</p>
            {lowest.map(|d| view! { <p class="over">{w::run_out(d)}</p> })}
        }.into_any(),
    }
}

// ---- Your months: where did the money go? ----

#[component]
fn Months() -> impl IntoView {
    let app = app();
    let month = RwSignal::new(app.now.get_untracked().period.from);
    let roses = move || app.view.with(|b| {
        let (today, year) = (app.today.get(), app.now.get().period.from.ymd().0);
        (1..=12).map(|m| {
            let from = Day::new(year, m, b.start_day);
            let kept = b.petals(from, today);
            let has = kept.iter().any(Option::is_some);
            view! {
                <button class="small-rose" disabled=!has aria-label=w::month_name(m) aria-pressed=move || (month.get() == from).to_string() on:click=move |_| month.set(from)>
                    <RoseImage kept=Signal::stored(kept) month=m/><span>{w::short_month(m)}</span>
                </button>
            }
        }).collect_view()
    });
    let numbers = move || app.view.with(|b| {
        let (today, p) = (app.today.get(), month.get().period(b.start_day));
        let before = p.from.add(-1).period(b.start_day);
        let (now, old) = (b.totals(Period { from: p.from, to: p.to.min(today) }), b.totals(before));
        let known = b.first_day().is_some_and(|f| f <= before.to);
        let finished = p.to < today;
        let (m, was) = (p.from.ymd().1, before.from.ymd().1);
        let compare = |c: Cents| if known { w::in_month(was, c) } else { String::new() };
        let top = now.categories.first().map_or(1, |c| c.1).max(1);
        let mut rows: Vec<_> = now.categories.iter().map(|(id, c)| Row { name: category_name(b, Some(id)), amount: money(*c), line: Some(*c as f64 / top as f64), ..Row::default() }.view()).collect();
        if now.not_recorded > 0 {
            rows.push(Row { name: w::NOT_RECORDED.into(), amount: money(now.not_recorded), ..Row::default() }.view());
        }
        view! {
            <div class="first">
                {figure(whole(now.expenses), w::spent_in(m), false)}
                {(known && finished).then(|| view! { <p class="sub">{w::less_than(now.expenses, old.expenses, was)}</p> })}
            </div>
            <div class="rest">
            {section(w::WHERE_IT_WENT, rows)}
            {section(w::IN_AND_OUT, vec![
                Row { name: w::INCOME.into(), sub: compare(old.income), amount: money(now.income), ..Row::default() }.view(),
                Row { name: w::EXPENSES.into(), sub: compare(old.expenses), amount: money(now.expenses), ..Row::default() }.view(),
            ])}
            {section(w::ALL_TOGETHER, vec![Row { name: w::NET_WORTH.into(), sub: w::NET_WORTH_IS.into(), amount: money(b.net_worth(today)), ..Row::default() }.view()])}
            </div>
        }
    });
    view! {
        {move || app.view.with(|b| b.entries.is_empty()).then(|| view! { <p class="hint">{w::NO_MONTH}</p> })}
        <div class="months">
            {numbers}
            <div class="year"><p class="hint">{w::TAP_A_MONTH}</p><div class="roses">{roses}</div></div>
        </div>
    }
}

#[component]
fn Settings() -> impl IntoView {
    let app = app();
    view! {
        <section>
            <h2>{w::REMIND}</h2>
            <div class="choices">{w::REMINDERS.map(|(n, text)| view! {
                <button aria-pressed=move || (app.reminder.get() == n).to_string() on:click=move |_| app.reminder.set(n)>{text}</button>
            }).collect_view()}</div>
        </section>
        <section>
            {Row { name: w::CATEGORIES.into(), ..Row::default() }.on(move || app.open(Sheet::Categories)).view()}
            {Row { name: w::QUICK.into(), ..Row::default() }.on(move || app.open(Sheet::Quick)).view()}
            {move || Row { name: w::THE_AGREEMENT.into(), sub: app.agreed.get().map_or(String::new(), w::agreed_on), ..Row::default() }.on(move || app.open(Sheet::Agreement)).view()}
        </section>
        <p class="hint">{w::LATER_SETTINGS}</p>
    }
}

#[component]
fn Search() -> impl IntoView {
    let app = app();
    let new = || RwSignal::new(String::new());
    let (text, group, account, category, from, to) = (new(), new(), new(), new(), new(), new());
    let (open, shown) = (RwSignal::new(false), RwSignal::new(50));
    let filters = [group, account, category, from, to];
    let all = |list: Vec<(String, String)>| [(String::new(), w::ALL.to_string())].into_iter().chain(list).collect::<Vec<_>>();
    let (accounts, categories) = app.book.with_untracked(|b| (
        all(b.accounts.iter().map(|a| (a.id.clone(), a.name.clone())).collect()),
        all(b.categories.iter().map(|c| (c.id.clone(), c.name.clone())).collect()),
    ));
    let groups = all(w::GROUPS.iter().enumerate().map(|(i, g)| (i.to_string(), g.1.to_string())).collect());
    let filter = Memo::new(move |_| {
        let some = |s: RwSignal<String>| Some(s.get()).filter(|s| !s.is_empty());
        shown.set(50);
        Filter {
            text: text.get(), group: group.get().parse::<usize>().ok().map(|i| w::GROUPS[i].0),
            account: some(account), category: some(category), from: Day::parse(&from.get()), to: Day::parse(&to.get()),
        }
    });
    let list = move || app.view.with(|b| {
        let (found, today) = (b.find(&filter.get()), app.today.get());
        if found.is_empty() {
            return view! { <p class="hint" role="status">{w::NOT_FOUND}</p> }.into_any();
        }
        let sum = |k| found.iter().filter(|e| e.kind == k).map(|e| e.amount).sum();
        let (n, spent, came) = (found.len(), sum(Kind::Expense), sum(Kind::Income));
        let days = found[..n.min(shown.get())].chunk_by(|a, b| a.date == b.date)
            .map(|day| section(&w::past_day(day[0].date, today), day.iter().map(|e| entry_row(b, e, None)).collect())).collect_view();
        let more = (n > shown.get()).then(|| view! { <div class="choices"><button on:click=move |_| shown.update(|n| *n += 100)>{w::SHOW_MORE}</button></div> });
        view! { <p class="sub" role="status">{w::found(n, spent, came)}</p>{days}{more} }.into_any()
    });
    view! {
        <label class="field"><span>{w::SEARCH_FOR}</span><input type="search" dir="auto" autocomplete="off" prop:value=text on:input=move |e| text.set(event_target_value(&e))/></label>
        <button class="text" aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>{w::FILTERS}</button>
        {move || open.get().then(|| view! {
            <div class="two">
                {pick(w::KIND, group, groups.clone())}
                {pick(w::CATEGORY, category, categories.clone())}
                {pick(w::ACCOUNT, account, accounts.clone())}
            </div>
            <div class="two">{field(w::FROM, "date", from)}{field(w::TO, "date", to)}</div>
        })}
        {move || filters.iter().any(|f| !f.get().is_empty()).then(|| view! { <button class="text" on:click=move |_| filters.iter().for_each(|f| f.set(String::new()))>{w::CLEAR}</button> })}
        {list}
    }
}

#[component]
fn Examples() -> impl IntoView {
    let app = app();
    view! {
        <p class="hint">{w::EXAMPLES_ARE}</p>
        {Sample::ALL.map(|(s, _, name)| view! {
            <button class="row" aria-pressed=move || (app.sample.get() == Some(s)).to_string() on:click=move |_| app.load(s)><span class="what"><span class="name">{name}</span></span></button>
        }).collect_view()}
    }
}
