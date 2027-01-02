//! The sheets that open over a page: add an entry, a planned item, a goal, and so on.
use crate::app::{App, Draft, Feature, Sheet, app};
use crate::device::new_id;
use crate::pages::{agreement_text, ask};
use crate::parts::{amount, choice, icon, list, seg};
use crate::words as w;
use leptos::html::Dialog;
use leptos::prelude::*;
use money::saved::Quick;
use money::*;
use wasm_bindgen::JsCast;

#[component]
pub fn Host() -> impl IntoView {
    let app = app();
    move || app.sheet.get().map(|s| view! { <Window sheet=s/> })
}

#[component]
fn Window(sheet: Sheet) -> impl IntoView {
    let app = app();
    let node = NodeRef::<Dialog>::new();
    // Give the focus back to the button that opened the sheet.
    let opener = StoredValue::new_local(document().active_element().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()));
    Effect::new(move |_| if let Some(d) = node.get() { let _ = d.show_modal(); });
    on_cleanup(move || if let Some(Some(e)) = opener.try_get_value() { let _ = e.focus(); });
    let title = match &sheet {
        Sheet::Entry(d) if d.edit.is_some() => w::edit(),
        Sheet::Entry(Draft { kind: Some(Kind::Move), .. }) => w::move_money(),
        Sheet::Entry(Draft { kind: Some(_), .. }) => w::debt(),
        Sheet::Entry(_) => w::add(),
        Sheet::Why => w::why(),
        Sheet::ChangeAmount(_) => w::change_amount(),
        Sheet::Planned(None) => w::add_bill(),
        Sheet::Planned(Some(_)) | Sheet::Ask(_) => w::bill(),
        Sheet::Goal(None) => w::add_goal(),
        Sheet::Goal(_) => w::goal(),
        Sheet::Budget(None) => w::add_budget(),
        Sheet::Budget(_) => w::budget(),
        Sheet::NewAccount(_) => w::new_account(),
        Sheet::EditAccount(_) => w::account(),
        Sheet::Categories => w::categories(),
        Sheet::Count(_) => w::how_much_now(),
        Sheet::Quick => w::quick(),
        Sheet::Agreement => w::the_agreement(),
    };
    let reads = matches!(sheet, Sheet::Why | Sheet::Ask(_) | Sheet::Categories | Sheet::Quick | Sheet::Agreement);
    let body = match sheet {
        Sheet::Entry(d) => view! { <EntryForm draft=d/> }.into_any(),
        Sheet::Why => why(app),
        Sheet::ChangeAmount(o) => change_amount(app, o),
        Sheet::Planned(o) => view! { <PlannedForm item=o/> }.into_any(),
        Sheet::Ask(o) => view! {
            <div class="asks">{ask(app, &o)}</div>
            <button type="button" class="lk" on:click=move |_| app.open(Sheet::Planned(Some(o.clone())))>{w::change_bill()}</button>
        }.into_any(),
        Sheet::Goal(id) => goal(app, id),
        Sheet::Budget(c) => budget(app, c),
        Sheet::NewAccount(usage) => new_account(app, usage),
        Sheet::EditAccount(id) => edit_account(app, id),
        Sheet::Categories => view! { <CategoryForm/> }.into_any(),
        Sheet::Count(id) => count(app, id),
        Sheet::Quick => view! { <QuickForm/> }.into_any(),
        Sheet::Agreement => agreement_text(),
    };
    view! {
        <dialog node_ref=node aria-labelledby="sheet-title"
            on:cancel=move |e: web_sys::Event| { e.prevent_default(); app.close() }
            on:click=move |e| if e.target() == e.current_target() { app.close() }>
            <div class="sheet">
                <div class="head"><h2 id="sheet-title">{title}</h2><button class="lk" type="button" on:click=move |_| app.close()>{if reads { w::close() } else { w::cancel() }}</button></div>
                {body}
            </div>
        </dialog>
    }
}

// ---- small form parts ----

type Text = RwSignal<String>;

fn typed(value: Text) -> impl Fn(web_sys::Event) {
    move |e| value.set(event_target_value(&e))
}
pub fn field(label: &'static str, kind: &'static str, value: Text) -> AnyView {
    view! { <label class="field"><span>{label}</span><input class="in" type=kind dir="auto" autocomplete="off" prop:value=value on:input=typed(value)/></label> }.into_any()
}
fn amount_field(label: &'static str, value: Text) -> AnyView {
    view! { <label class="field"><span>{label}</span><input class="in" type="text" inputmode="decimal" autocomplete="off" prop:value=value on:input=typed(value)/></label> }.into_any()
}
/// On a phone the keys under it write in it, so its own keyboard stays closed.
fn big_amount(value: Text) -> AnyView {
    let app = app();
    view! { <label class="amt"><input class="amount" type="text" inputmode=move || if app.wide() { "decimal" } else { "none" } autocomplete="off" autofocus placeholder="0" dir="ltr" aria-label=w::amount_() prop:value=value on:input=typed(value)/><i>{w::cur()}</i></label> }.into_any()
}
///
/// They go away while the keyboard of the phone writes in another field, and come back with the amount.
/// Not on blur: a button that moves under the finger would be missed.
fn keys(value: Text) -> AnyView {
    let app = app();
    let away = RwSignal::new(false);
    let listener = window_event_listener(leptos::ev::focusin, move |e| {
        let Some(e) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        if e.matches(".amount").unwrap_or(false) {
            away.set(false);
        } else if e.matches("dialog input.in:not([type=date])").unwrap_or(false) {
            away.set(true);
        }
    });
    on_cleanup(move || listener.remove());
    let press = move |k: &'static str| value.update(|v| match k {
        "del" => drop(v.pop()),
        "." if v.contains(['.', ',']) => (),
        "." if v.is_empty() => v.push_str("0."),
        // Two centimes digits, and no zero in front.
        _ if v.split(['.', ',']).nth(1).is_some_and(|c| c.len() >= 2) || v.len() >= 10 => (),
        _ => {
            if v == "0" && k != "." { v.clear() }
            v.push_str(k);
        }
    });
    (move || (!app.wide() && !away.get()).then(|| view! {
        <div class="pad" dir="ltr">{["1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "0", "del"].map(|k| view! {
            <button type="button" aria-label=if k == "del" { w::delete() } else { k } on:click=move |_| press(k)>{if k == "del" { icon("erase", "") } else { k.into_any() }}</button>
        }).collect_view()}</div>
    })).into_any()
}
pub fn pick(label: &'static str, value: Text, options: Vec<(String, String)>) -> AnyView {
    view! {
        <label class="field"><span>{label}</span>
            <select class="in" on:change=move |e| value.set(event_target_value(&e))>
                {options.into_iter().map(|(id, name)| { let mine = id.clone(); view! { <option value=id selected=move || value.get() == mine>{name}</option> } }).collect_view()}
            </select>
        </label>
    }.into_any()
}
/// Up to three are buttons, more are a list with its name.
fn pick_few(label: &'static str, value: Text, options: Vec<(String, String)>) -> AnyView {
    if options.len() > 3 {
        return pick(label, value, options);
    }
    let buttons = options.into_iter().map(|(id, name)| { let mine = id.clone(); choice(name, move || value.get() == mine, move || value.set(id.clone())) }).collect();
    seg(label, "", buttons)
}
fn problem(text: RwSignal<&'static str>) -> AnyView {
    view! { <p class="err" role="alert">{move || text.get()}</p> }.into_any()
}
/// A form with its error line and its button. `save` returns what is wrong, or nothing.
fn form(fields: AnyView, button: &'static str, extra: Option<AnyView>, save: impl Fn() -> Result<(), &'static str> + 'static) -> AnyView {
    let wrong = RwSignal::new("");
    view! {
        <form novalidate on:submit=move |e| { e.prevent_default(); if let Err(t) = save() { wrong.set(t) } }>
            {fields}
            {extra.map(|x| view! { <div class="two-b">{x}</div> })}
            <div class="sv">{problem(wrong)}<button class="add" type="submit">{button}</button></div>
        </form>
    }.into_any()
}
fn small(text: &'static str, act: impl Fn() + 'static) -> AnyView {
    view! { <button type="button" class="sm" on:click=move |_| act()>{text}</button> }.into_any()
}

fn amount_of(t: Text) -> Result<Cents, &'static str> {
    parse_amount(&t.get_untracked()).filter(|c| *c > 0).ok_or(w::need_amount())
}
fn name_of(t: Text) -> Result<String, &'static str> {
    let s = t.get_untracked().trim().to_string();
    if s.is_empty() { Err(w::need_name()) } else { Ok(s) }
}
fn plain(c: Cents) -> String {
    money(c).replace(',', "")
}
fn some(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}
/// Hidden ones are left out, except `now`, the one already chosen.
fn accounts(b: &Book, only: Option<Use>, now: &str) -> Vec<(String, String)> {
    let app = app();
    b.accounts.iter().filter(|a| !a.archived && app.uses(a.usage) || a.id == now).filter(|a| only.is_none_or(|u| a.usage == u)).map(|a| (a.id.clone(), a.name.clone())).collect()
}
/// The buttons the app gave speak the language of the user. Their own stay as typed.
fn quick_name(q: &Quick) -> String {
    let given = saved::Saved::default().settings.quick.contains(q);
    w::known(&q.name).filter(|_| given).map_or(q.name.clone(), String::from)
}
fn categories(b: &Book, income: bool, now: &str) -> Vec<(String, String)> {
    b.categories.iter().filter(|c| !c.archived || c.id == now).filter(|c| c.income == income || c.id == "other").map(|c| (c.id.clone(), c.name.clone())).collect()
}

// ---- add or change an entry ----

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Expense,
    Income,
    Move,
    Debt,
}

/// The last days, one touch away.
fn day_strip(app: App, date: Text) -> AnyView {
    let today = app.today.get_untracked();
    let day = move || Day::parse(&date.get());
    let end = Memo::new(move |old: Option<&Day>| {
        let d = day().unwrap_or(today);
        match old { Some(e) if d <= *e && d > e.add(-7) => *e, _ => d.add(3).min(today).max(d) }
    });
    view! {
        <div class="strip" role="group" aria-label=w::day()>{move || (0..7).map(|i| end.get().add(i - 6)).map(|d| view! {
            <button type="button" aria-pressed=move || (day() == Some(d)).to_string() aria-label=w::full_day(d) on:click=move |_| date.set(d.to_string())>
                <small>{if d == today { w::today_() } else { w::short_day(d) }}</small><b>{d.ymd().2}</b>
            </button>
        }).collect_view()}</div>
    }.into_any()
}

#[component]
fn EntryForm(draft: Draft) -> impl IntoView {
    let app = app();
    let book = app.view.get_untracked();
    let today = app.today.get_untracked();
    let old = draft.edit.as_ref().and_then(|id| book.entries.iter().find(|e| e.id == *id)).cloned();
    let fixed = old.as_ref().is_some_and(|e| matches!(e.kind, Kind::FixUp | Kind::FixDown | Kind::ValueUp | Kind::ValueDown));
    let kind = old.as_ref().map(|e| e.kind).or(draft.kind).unwrap_or(Kind::Expense);
    let tab = RwSignal::new(match kind {
        Kind::Income => Tab::Income,
        Kind::Move => Tab::Move,
        k if k.is_debt() => Tab::Debt,
        _ => Tab::Expense,
    });
    let debt = RwSignal::new(if kind.is_debt() { kind } else { Kind::Lent });
    let open = |u: Use| book.accounts.iter().find(move |a| a.usage == u && !a.archived).map(|a| a.id.clone());
    let last_used = book.entries.iter().rev().find(|e| matches!(e.kind, Kind::Expense | Kind::Income) && e.planned.is_none() && book.account(&e.account).is_some_and(|a| a.usage == Use::Spend && !a.archived)).map(|e| e.account.clone());
    let default_account = last_used.or_else(|| open(Use::Spend)).unwrap_or_default();
    let default_to = open(Use::Save).or_else(|| book.accounts.iter().find(|a| !a.archived && a.id != default_account).map(|a| a.id.clone())).unwrap_or_default();
    let from = |f: fn(&Entry) -> Option<String>, other: Option<String>, last: &str| RwSignal::new(old.as_ref().and_then(f).or(other).unwrap_or(last.into()));
    let amount = from(|e| Some(plain(e.amount)), draft.amount.map(plain), "");
    let name = from(|e| Some(e.name.clone()), None, "");
    let account = from(|e| Some(e.account.clone()), draft.account, &default_account);
    let to = from(|e| e.to.clone(), draft.to, &default_to);
    let category = from(|e| e.category.clone(), None, if kind == Kind::Income { "salary" } else { "food" });
    let date = from(|e| Some(e.date.to_string()), draft.date.map(|d| d.to_string()), &today.to_string());
    let note = from(|e| Some(e.note.clone()), None, "");
    let goal = from(|e| e.goal.clone(), None, "");
    let who_now = old.as_ref().and_then(|e| e.person.as_ref()).and_then(|p| book.people.iter().find(|x| x.id == *p)).map(|p| p.name.clone());
    let who = RwSignal::new(who_now.or(draft.person).unwrap_or_default());
    let pay_back = RwSignal::new(String::new());
    let counts = RwSignal::new(old.as_ref().is_none_or(|e| e.counts || e.kind != Kind::Income));
    let chose_category = RwSignal::new(old.is_some());
    let more = RwSignal::new(old.as_ref().is_some_and(|e| !e.note.is_empty()));

    // The category follows the last entry with the same name.
    let guess = move |text: String| {
        let typed = text.trim().to_lowercase();
        if !chose_category.get_untracked() && typed.chars().count() >= 2 {
            let income = tab.get_untracked() == Tab::Income;
            app.view.with_untracked(|b| {
                let same = |e: &&Entry| (e.kind == Kind::Income) == income && e.category.is_some() && e.name.to_lowercase().starts_with(&typed);
                if let Some(c) = b.entries.iter().rev().find(same).and_then(|e| e.category.clone()) {
                    category.set(c);
                }
            });
        }
        name.set(text);
    };
    let tab_button = move |t: Tab, text: &'static str| choice(text, move || tab.get() == t, move || {
        tab.set(t);
        if !chose_category.get_untracked() { category.set(if t == Tab::Income { "salary".into() } else { "food".into() }) }
    });
    let debt_button = move |k: Kind, text: &'static str| choice(text, move || debt.get() == k, move || debt.set(k));
    let names: Vec<_> = { let mut n: Vec<_> = book.entries.iter().filter(|e| !e.name.is_empty()).map(|e| e.name.clone()).collect(); n.sort(); n.dedup(); n };
    let people: Vec<_> = book.people.iter().map(|p| p.name.clone()).collect();
    let quick = move || (tab.get() == Tab::Expense && !chose_category.get() && !app.quick.with(Vec::is_empty)).then(|| view! {
        <div class="quick" role="group" aria-label=w::quick()>{app.quick.get().into_iter().map(|q| {
            let text = quick_name(&q);
            let set = text.clone();
            view! { <button type="button" class="sm" on:click=move |_| {
                if amount.get_untracked().is_empty() { amount.set(plain(q.amount)) }
                name.set(set.clone());
                category.set(q.category.clone());
            }><bdi>{text}</bdi></button> }
        }).collect_view()}</div>
    });
    let all = book.clone();
    let has_goals = app.has(Feature::Goals) && !book.goals.is_empty();
    let rest = move || {
        let b = &all;
        match tab.get() {
            Tab::Move => view! {
                {pick(w::from(), account, accounts(b, None, &account.get_untracked()))}
                {pick(w::to(), to, accounts(b, None, &to.get_untracked()))}
                {has_goals.then(|| pick(w::for_goal(), goal, [(String::new(), w::none().into())].into_iter().chain(b.goals.iter().map(|g| (g.id.clone(), g.name.clone()))).collect()))}
                {field(w::date(), "date", date)}
            }.into_any(),
            Tab::Debt => view! {
                <div class="chips half" role="group" aria-label=w::debt()>{debt_button(Kind::Lent, w::i_lent())}{debt_button(Kind::Borrowed, w::i_borrowed())}{debt_button(Kind::GotBack, w::they_paid())}{debt_button(Kind::PaidBack, w::i_paid())}</div>
                <label class="field"><span>{w::who()}</span><input class="in" type="text" dir="auto" list="people" autocomplete="off" maxlength="40" prop:value=who on:input=move |e| who.set(event_target_value(&e))/></label>
                {pick_few(w::account(), account, accounts(b, Some(Use::Spend), &account.get_untracked()))}
                <div class="two">{field(w::date(), "date", date)}{move || matches!(debt.get(), Kind::Lent | Kind::Borrowed).then(|| field(w::pay_back_by_optional(), "date", pay_back))}</div>
            }.into_any(),
            t => {
                let income = t == Tab::Income;
                let (places, cats) = (accounts(b, (!income).then_some(Use::Spend), &account.get_untracked()), categories(b, income, &category.get_untracked()));
                let chips = cats.into_iter().map(|(id, name)| {
                    let mine = id.clone();
                    choice(name, move || category.get() == mine, move || { chose_category.set(true); category.set(id.clone()) })
                }).collect_view();
                view! {
                    <input class="in" type="text" dir="auto" list="names" autocomplete="off" maxlength="60" placeholder=w::name_optional() aria-label=w::name_() prop:value=name on:input=move |e| guess(event_target_value(&e))/>
                    {quick}
                    <div class="chips" role="group" aria-label=w::category()>{chips}</div>
                    <div class="line2">
                        {(places.len() > 1).then(|| pick_few(if income { w::into() } else { w::paid_from() }, account, places))}
                        {move || (!more.get()).then(|| view! { <button type="button" class="lk" on:click=move |_| more.set(true)>{w::more_details()}</button> })}
                    </div>
                    {move || more.get().then(|| view! {
                        <div class="two">{field(w::date(), "date", date)}{field(w::note(), "text", note)}</div>
                        {(income && (app.has(Feature::Saving) || app.has(Feature::Investing))).then(|| view! {
                            <label class="tick"><input type="checkbox" prop:checked=counts on:change=move |e| counts.set(event_target_checked(&e))/>{w::counts()}</label>
                        })}
                    })}
                }.into_any()
            }
        }
    };
    let editing = old.clone();
    let save = move || -> Result<(), &'static str> {
        let cents = amount_of(amount)?;
        let day = Day::parse(&date.get_untracked()).ok_or(w::need_date())?;
        if day < Day::new(2000, 1, 1) {
            return Err(w::need_late_date());
        }
        let t = tab.get_untracked();
        let kind = match (&editing, t) {
            (Some(e), _) if fixed => e.kind,
            (_, Tab::Expense) => Kind::Expense,
            (_, Tab::Income) => Kind::Income,
            (_, Tab::Move) => Kind::Move,
            (_, Tab::Debt) => debt.get_untracked(),
        };
        let b = app.book.get_untracked();
        let (from, into) = (account.get_untracked(), to.get_untracked());
        let typed = name.get_untracked().trim().to_string();
        let income = kind == Kind::Income;
        let cat = matches!(t, Tab::Expense | Tab::Income).then(|| category.get_untracked());
        // Without a name, a row shows its category, in the language of the day. A bill keeps a name.
        let text = if typed.is_empty() { app.view.get_untracked().categories.iter().find(|c| Some(&c.id) == cat.as_ref()).map_or(String::new(), |c| c.name.clone()) } else { typed.clone() };
        if day > today {
            if !matches!(t, Tab::Expense | Tab::Income) || editing.is_some() || !app.has(Feature::Bills) {
                return Err(w::need_past_date());
            }
            let id = new_id();
            app.close();
            app.change(w::will_ask(), |b| b.rules.push(Rule {
                id, income, name: text, amount: cents, account: from, category: cat, unit: None, every: 1, start: day, end: None, counts: income && counts.get_untracked(), made_on: today, reminder: None,
            }));
            return Ok(());
        }
        let goal_id = if kind == Kind::Move { some(goal.get_untracked()) } else { None };
        if kind == Kind::Move {
            if from == into {
                return Err(w::need_two_accounts());
            }
            let holds = |id: &str| b.goals.iter().any(|g| Some(&g.id) == goal_id.as_ref() && g.account == id);
            if goal_id.is_some() && !holds(&from) && !holds(&into) {
                return Err(w::goal_elsewhere());
            }
        }
        let mut person = None;
        let mut new_person = None;
        if kind.is_debt() {
            let n = name_of(who)?;
            let due = Day::parse(&pay_back.get_untracked());
            match b.people.iter().find(|p| p.name.to_lowercase() == n.to_lowercase()) {
                Some(p) => person = Some((p.id.clone(), due)),
                None => {
                    let id = new_id();
                    new_person = Some(Person { id: id.clone(), name: n, due });
                    person = Some((id, due));
                }
            }
        }
        let e = Entry {
            id: editing.as_ref().map_or_else(new_id, |e| e.id.clone()),
            kind, amount: cents, date: day, account: from,
            to: (kind == Kind::Move).then_some(into),
            category: cat, name: if kind.is_debt() || kind == Kind::Move { String::new() } else { typed },
            note: note.get_untracked().trim().into(),
            person: person.as_ref().map(|p| p.0.clone()),
            goal: goal_id,
            planned: editing.as_ref().and_then(|e| e.planned.clone()),
            counts: income && counts.get_untracked(),
        };
        // Goals can never hold more than their account.
        let mut after = b.clone();
        after.entries.retain(|x| x.id != e.id);
        after.entries.push(e.clone());
        let last = after.entries.iter().map(|x| x.date).max().unwrap_or(today).max(today);
        if app.has(Feature::Goals) && after.accounts.iter().any(|a| after.goals.iter().any(|g| g.account == a.id) && after.not_assigned(&a.id, last) < 0) {
            return Err(w::goals_hold_more());
        }
        app.close();
        app.day.set(day.max(app.now.get_untracked().period.from));
        app.change(if editing.is_some() { w::saved() } else { w::added() }, move |b| {
            b.people.extend(new_person);
            if let Some((id, Some(due))) = person {
                b.people.iter_mut().filter(|p| p.id == id).for_each(|p| p.due = Some(due));
            }
            match b.entries.iter_mut().find(|x| x.id == e.id) {
                Some(x) => *x = e,
                None => b.entries.push(e),
            }
        });
        Ok(())
    };
    let delete = old.as_ref().map(|e| {
        let e = e.clone();
        small(w::delete(), move || {
            let e = e.clone();
            app.close();
            app.change(w::deleted(), move |b| {
                b.entries.retain(|x| x.id != e.id);
                // A bill whose payment is deleted waits again.
                b.answers.retain(|a| Some(&a.occurrence) != e.planned.as_ref());
            });
        })
    });
    // Only what makes sense for this user: a move needs two accounts.
    let movable = book.accounts.iter().filter(|a| !a.archived && app.uses(a.usage)).count() > 1 || kind == Kind::Move;
    let tabs = (!fixed && draft.kind.is_none()).then(|| {
        let mut all = vec![tab_button(Tab::Expense, w::expense()), tab_button(Tab::Income, w::income())];
        if movable { all.push(tab_button(Tab::Move, w::move_())) }
        if app.has(Feature::Debts) || kind.is_debt() { all.push(tab_button(Tab::Debt, w::debt())) }
        seg(w::add(), "", all)
    });
    let fields = view! {
        {tabs}
        {move || (!fixed && matches!(tab.get(), Tab::Expense | Tab::Income)).then(|| day_strip(app, date))}
        {big_amount(amount)}
        {keys(amount)}
        {(!fixed).then_some(rest)}
        {fixed.then(|| field(w::date(), "date", date))}
        <datalist id="names">{names.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
        <datalist id="people">{people.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
    }.into_any();
    form(fields, w::save(), delete, save)
}

// ---- the other sheets ----

/// From the money in the accounts down to what is left. The lines add up.
fn why(app: App) -> AnyView {
    let v = app.now.get_untracked();
    let line = |name: String, c: Cents, last: bool| view! { <li class="row" class:total=last><span class="what"><b>{name}</b></span>{amount(c)}</li> }.into_any();
    let less = |name: &str, c: Cents| (c > 0).then(|| line(name.into(), -c, false));
    let rows = [Some(line(w::money_to_use().into(), v.spendable, false)), less(w::bills_to_come(), v.planned_left), less(w::debts_to_pay(), v.debts_due),
        less(w::to_set_aside(), v.reserved), Some(line(w::left_until(v.period.to), v.free, true))];
    view! {
        {list(rows.into_iter().flatten().collect())}
        {(v.borrowed > 0).then(|| view! { <p class="ex">{w::borrowed_part(v.borrowed)}</p> })}
    }.into_any()
}

fn change_amount(app: App, o: Occurrence) -> AnyView {
    let amount = RwSignal::new(plain(o.amount));
    let fields = view! { <p class="ex"><bdi>{o.name.clone()}</bdi></p>{big_amount(amount)}{keys(amount)} }.into_any();
    form(fields, w::add(), None, move || {
        let c = amount_of(amount)?;
        app.close();
        app.answer(&o, Some(c));
        Ok(())
    })
}

#[component]
fn PlannedForm(item: Option<Occurrence>) -> impl IntoView {
    let app = app();
    let b = app.view.get_untracked();
    let today = app.today.get_untracked();
    let rule = item.as_ref().and_then(|o| b.rules.iter().find(|r| r.id == o.rule)).cloned();
    // Once a day was answered, its dates stay. Only the name, the amount and the place can change.
    let answered = rule.as_ref().is_some_and(|r| b.answers.iter().any(|a| a.occurrence.starts_with(&format!("{}:", r.id))));
    let text = |f: fn(&Rule) -> String, other: &str| RwSignal::new(rule.as_ref().map_or(other.into(), f));
    let amount = text(|r| plain(r.amount), "");
    let name = text(|r| r.name.clone(), "");
    let start = text(|r| r.start.to_string(), &today.add(1).to_string());
    let account = text(|r| r.account.clone(), &b.accounts[0].id);
    let category = text(|r| r.category.clone().unwrap_or("other".into()), "bills");
    let income = RwSignal::new(rule.as_ref().is_some_and(|r| r.income));
    let unit = text(|r| w::unit(r.unit).into(), "month");
    let every = text(|r| r.every.to_string(), "1");
    let end = text(|r| r.end.map_or(String::new(), |d| d.to_string()), "");
    let remind = text(|r| r.reminder.map_or(String::new(), |n| n.to_string()), "");
    let reminders = move || {
        let usual = if unit.get().is_empty() { (String::new(), w::off().to_string()) } else { (String::new(), w::as_settings(app.reminder.get())) };
        let own = (if unit.get().is_empty() { 1 } else { 0 })..=2;
        [usual].into_iter().chain(own.map(|n| (n.to_string(), w::days_before(n).to_string()))).collect::<Vec<_>>()
    };
    let units = w::repeat().map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    let cats = b.clone();
    let places = accounts(&b, None, &account.get_untracked());
    let fields = view! {
        {(!answered).then(|| seg(w::bill(), "", vec![
            choice(w::bill(), move || !income.get(), move || { income.set(false); category.set("bills".into()) }),
            choice(w::income(), move || income.get(), move || { income.set(true); category.set("salary".into()) }),
        ]))}
        {big_amount(amount)}
        {keys(amount)}
        {field(w::name_(), "text", name)}
        {(!answered).then(|| view! { <div class="two">{field(w::its_day(), "date", start)}{pick(w::repeats(), unit, units)}{move || (!unit.get().is_empty()).then(|| amount_field(w::every_n(), every))}</div> })}
        <div class="two">{pick(w::account(), account, places)}{move || pick(w::category(), category, categories(&cats, income.get(), &category.get_untracked()))}</div>
        <div class="two">
            {move || app.notifications.get().then(|| pick(w::remind_one(), remind, reminders()))}
            {move || (!unit.get().is_empty()).then(|| field(w::until(), "date", end))}
        </div>
    }.into_any();
    let extra = item.map(|o| {
        let id = o.rule.clone();
        view! {
            {small(w::not_this_time(), move || { app.close(); app.answer(&o, None) })}
            {small(w::delete(), move || {
                let id = id.clone();
                app.close();
                // Days that were answered stay. The rest stops.
                app.change(w::deleted(), move |b| {
                    let last = b.answers.iter().filter_map(|a| a.occurrence.strip_prefix(&format!("{id}:")).and_then(Day::parse)).max();
                    match last {
                        Some(d) => b.rules.iter_mut().filter(|r| r.id == id).for_each(|r| r.end = Some(d)),
                        None => b.rules.retain(|r| r.id != id),
                    }
                });
            })}
        }.into_any()
    });
    form(fields, if rule.is_some() { w::save() } else { w::add() }, extra, move || {
        let cents = amount_of(amount)?;
        let name = name_of(name)?;
        let start = Day::parse(&start.get_untracked()).filter(|d| *d >= Day::new(2000, 1, 1)).ok_or(w::need_date())?;
        let every = every.get_untracked().parse::<u32>().ok().filter(|n| (1..=99).contains(n)).ok_or(w::need_1_99())?;
        // The days that have an answer stay inside.
        let last = rule.as_ref().and_then(|r| b.answers.iter().filter_map(|a| a.occurrence.strip_prefix(&format!("{}:", r.id)).and_then(Day::parse)).max());
        let end = match (unit.get_untracked().as_str(), end.get_untracked().as_str()) {
            ("", _) | (_, "") => None,
            (_, d) => Some(Day::parse(d).filter(|d| *d >= start && last.is_none_or(|l| *d >= l)).ok_or(w::need_end())?),
        };
        let new = Rule {
            id: rule.as_ref().map_or_else(new_id, |r| r.id.clone()),
            income: income.get_untracked(), name, amount: cents, account: account.get_untracked(), category: Some(category.get_untracked()),
            unit: match unit.get_untracked().as_str() { "day" => Some(Unit::Day), "week" => Some(Unit::Week), "month" => Some(Unit::Month), "year" => Some(Unit::Year), _ => None },
            every, start, end, reminder: remind.get_untracked().parse().ok(),
            counts: income.get_untracked(), made_on: rule.as_ref().map_or(today, |r| r.made_on),
        };
        app.asked_unusual.set(true);
        app.close();
        app.change(if rule.is_some() { w::saved() } else { w::will_ask() }, move |b| match b.rules.iter_mut().find(|r| r.id == new.id) {
            Some(r) => *r = new,
            None => b.rules.push(new),
        });
        Ok(())
    })
}

fn goal(app: App, id: Option<String>) -> AnyView {
    let b = app.view.get_untracked();
    let places = accounts(&b, Some(Use::Save), "");
    if places.is_empty() {
        return view! { <p class="none">{w::need_account()}</p><button type="button" class="add" on:click=move |_| app.open(Sheet::NewAccount(Use::Save))>{w::new_account()}</button> }.into_any();
    }
    let old = id.and_then(|id| b.goals.iter().find(|g| g.id == id).cloned());
    let text = |f: fn(&Goal) -> String, other: &str| RwSignal::new(old.as_ref().map_or(other.into(), f));
    let (name, target) = (text(|g| g.name.clone(), ""), text(|g| plain(g.target), ""));
    let date = text(|g| g.date.map_or(String::new(), |d| d.to_string()), "");
    let place = text(|g| g.account.clone(), &places[0].0);
    let fields = view! { {field(w::name_(), "text", name)}{amount_field(w::target(), target)}{field(w::by(), "date", date)}{old.is_none().then(|| pick(w::account(), place, places))} }.into_any();
    let extra = old.clone().map(|g| view! { <button type="button" class="sm" on:click=move |_| {
        let id = g.id.clone();
        app.close();
        app.change(w::deleted(), move |b| {
            b.goals.retain(|x| x.id != id);
            b.entries.iter_mut().filter(|e| e.goal.as_ref() == Some(&id)).for_each(|e| e.goal = None);
        });
    }>{w::delete()}</button> }.into_any());
    form(fields, w::save(), extra, move || {
        let g = Goal { name: name_of(name)?, target: amount_of(target)?, date: Day::parse(&date.get_untracked()), account: place.get_untracked(),
            id: old.as_ref().map_or_else(new_id, |g| g.id.clone()) };
        app.close();
        app.change(w::saved(), move |b| match b.goals.iter_mut().find(|x| x.id == g.id) { Some(x) => *x = g, None => b.goals.push(g) });
        Ok(())
    })
}

fn budget(app: App, cat: Option<String>) -> AnyView {
    let b = app.view.get_untracked();
    let old = cat.and_then(|c| b.budgets.iter().find(|x| x.category == c).cloned());
    let free: Vec<_> = categories(&b, false, "").into_iter().filter(|c| !b.budgets.iter().any(|x| x.category == c.0)).collect();
    let category = RwSignal::new(old.as_ref().map(|o| o.category.clone()).or(free.first().map(|f| f.0.clone())).unwrap_or_default());
    let limit = RwSignal::new(old.as_ref().map_or(String::new(), |o| plain(o.amount)));
    let many = old.is_none() && b.budgets.len() >= 3;
    let title = old.as_ref().map(|o| b.categories.iter().find(|c| c.id == o.category).map_or(String::new(), |c| c.name.clone()));
    let fields = view! {
        {many.then(|| view! { <p class="ex">{w::few_budgets()}</p> })}
        {match title { Some(t) => view! { <p class="ex">{t}</p> }.into_any(), None => pick(w::category(), category, free) }}
        {amount_field(w::limit(), limit)}
    }.into_any();
    let extra = old.map(|o| view! { <button type="button" class="sm" on:click=move |_| { let c = o.category.clone(); app.close(); app.change(w::deleted(), move |b| b.budgets.retain(|x| x.category != c)) }>{w::delete()}</button> }.into_any());
    form(fields, w::save(), extra, move || {
        let x = Budget { category: category.get_untracked(), amount: amount_of(limit)? };
        app.close();
        app.change(w::saved(), move |b| match b.budgets.iter_mut().find(|y| y.category == x.category) { Some(y) => *y = x, None => b.budgets.push(x) });
        Ok(())
    })
}

fn use_id(usage: Use) -> String {
    match usage { Use::Spend => "spend", Use::Save => "save", Use::Invest => "invest" }.into()
}
fn use_of(id: Text) -> Use {
    match id.get_untracked().as_str() { "spend" => Use::Spend, "save" => Use::Save, _ => Use::Invest }
}
fn pick_use(app: App, usage: Text) -> Option<AnyView> {
    let now = usage.get_untracked();
    let uses: Vec<_> = w::uses().into_iter().zip([Use::Spend, Use::Save, Use::Invest]).filter(|(x, u)| app.uses(*u) || x.0 == now).map(|(x, _)| (x.0.to_string(), x.1.to_string())).collect();
    (uses.len() > 1).then(|| pick(w::use_(), usage, uses))
}

fn new_account(app: App, usage: Use) -> AnyView {
    let (name, opening, usage) = (RwSignal::new(String::new()), RwSignal::new("0".to_string()), RwSignal::new(use_id(usage)));
    let fields = view! { {field(w::name_(), "text", name)}{pick_use(app, usage)}{amount_field(w::in_it_now(), opening)} }.into_any();
    form(fields, w::add(), None, move || {
        let a = Account { name: name_of(name)?, opening: parse_amount(&opening.get_untracked()).ok_or(w::need_amount())?, id: new_id(), usage: use_of(usage), archived: false };
        app.close();
        app.change(w::added(), move |b| b.accounts.push(a));
        Ok(())
    })
}

fn edit_account(app: App, id: String) -> AnyView {
    let today = app.today.get_untracked();
    let Some((a, in_use)) = app.view.with_untracked(|b| b.account(&id).cloned().map(|a| (a, b.in_use(&id, today)))) else { return view! { <p>{w::no_account()}</p> }.into_any() };
    let (name, usage) = (RwSignal::new(a.name.clone()), RwSignal::new(use_id(a.usage)));
    let set = move |f: Box<dyn FnOnce(&mut Account)>| {
        app.close();
        app.change(w::saved(), |b| if let Some(x) = b.accounts.iter_mut().find(|x| x.id == id) { f(x) });
    };
    let hide = {
        let set = set.clone();
        match in_use {
            _ if a.archived => view! { <button type="button" class="sm" on:click=move |_| set.clone()(Box::new(|a| a.archived = false))>{w::show_again()}</button> }.into_any(),
            None => view! { <button type="button" class="sm" on:click=move |_| set.clone()(Box::new(|a| a.archived = true))>{w::hide_account()}</button> }.into_any(),
            Some(why) => {
                let why = match why { InUse::Money(c) => w::account_has_money(c), InUse::Plans => w::account_has_plans().into(), InUse::Last => w::account_is_last().into() };
                let told = RwSignal::new(false);
                view! { <button type="button" class="sm" on:click=move |_| told.set(true)>{w::hide_account()}</button><p class="err" role="alert">{move || told.get().then(|| why.clone())}</p> }.into_any()
            }
        }
    };
    let last = in_use == Some(InUse::Last) || app.book.with_untracked(|b| !b.accounts.iter().any(|x| x.id != a.id && x.usage == Use::Spend && !x.archived));
    form(view! { {field(w::name_(), "text", name)}{pick_use(app, usage)} }.into_any(), w::save(), Some(hide), move || {
        let (name, usage) = (name_of(name)?, use_of(usage));
        if last && a.usage == Use::Spend && usage != Use::Spend {
            return Err(w::account_is_last());
        }
        set.clone()(Box::new(move |a| { a.name = name; a.usage = usage }));
        Ok(())
    })
}

#[component]
fn CategoryForm() -> impl IntoView {
    let app = app();
    let (name, kind) = (RwSignal::new(String::new()), RwSignal::new("expense".to_string()));
    let taken = move |id: &str, n: &str| app.view.with_untracked(|b| b.categories.iter().any(|c| c.id != id && simple(&c.name) == simple(n)));
    let wrong = RwSignal::new("");
    let edit = move |id: &str, f: &dyn Fn(&mut Category)| app.change(w::saved(), |b| b.categories.iter_mut().filter(|c| c.id == id).for_each(f));
    let list = move || app.view.with(|b| b.categories.iter().map(|c| {
        let (id, id2, old, hidden) = (c.id.clone(), c.id.clone(), c.name.clone(), c.archived);
        let rename = move |e| {
            let n = event_target_value(&e).trim().to_string();
            if n.is_empty() || n == old { return wrong.set(""); }
            if taken(&id, &n) { return wrong.set(w::name_taken()); }
            wrong.set("");
            edit(&id, &|c| c.name = n.clone());
        };
        let hide = (c.id != "other").then(|| view! { <button type="button" class="lk" aria-label=format!("{} {}", if hidden { w::show_again() } else { w::hide() }, c.name) on:click=move |_| edit(&id2, &|c| c.archived = !hidden)>{if hidden { w::show_again() } else { w::hide() }}</button> });
        view! { <div class="edit"><input class="in" type="text" dir="auto" maxlength="40" aria-label=w::name_() class:off=hidden prop:value=c.name.clone() on:change=rename/>{hide}</div> }
    }).collect_view());
    view! {
        {list}
        {problem(wrong)}
        <h3>{w::new_category()}</h3>
        {form(view! { <div class="two">{field(w::name_(), "text", name)}{pick(w::use_(), kind, vec![("expense".into(), w::expense().into()), ("income".into(), w::income().into())])}</div> }.into_any(), w::add(), None, move || {
            let n = name_of(name)?;
            if taken("", &n) { return Err(w::name_taken()); }
            let c = Category { id: new_id(), name: n, income: kind.get_untracked() == "income", archived: false };
            app.change(w::added(), move |b| b.categories.push(c));
            name.set(String::new());
            Ok(())
        })}
    }
}

fn count(app: App, id: String) -> AnyView {
    let today = app.today.get_untracked();
    let (now, invest) = app.book.with_untracked(|b| (b.balance(&id, today), b.account(&id).is_some_and(|a| a.usage == Use::Invest)));
    let amount = RwSignal::new(String::new());
    let fields = view! { <p class="ex">{w::app_has(now, invest)}</p>{big_amount(amount)}{keys(amount)} }.into_any();
    form(fields, w::save(), None, move || {
        let real = parse_amount(&amount.get_untracked()).ok_or(w::need_amount())?;
        app.close();
        let kind = match (invest, real > now) { (true, true) => Kind::ValueUp, (true, false) => Kind::ValueDown, (false, true) => Kind::FixUp, (false, false) => Kind::FixDown };
        if real == now {
            app.say(w::the_same(), None);
        } else {
            let e = Entry { id: new_id(), ..Entry::new(kind, (real - now).abs(), today, &id, "") };
            app.change(w::saved(), move |b| b.entries.push(e));
        }
        Ok(())
    })
}

#[component]
fn QuickForm() -> impl IntoView {
    let app = app();
    let (name, amount, category) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new("food".to_string()));
    let cats = app.view.with_untracked(|b| categories(b, false, ""));
    view! {
        {move || app.quick.get().into_iter().enumerate().map(|(i, q)| view! {
            <div class="row"><span class="what"><b><bdi>{quick_name(&q)}</bdi></b><small>{w::amount(q.amount)}</small></span>
                <button type="button" class="lk" aria-label=w::delete_this(&q.name) on:click=move |_| app.quick.update(|l| { l.remove(i); })>{w::delete()}</button></div>
        }).collect_view()}
        {form(view! { <div class="two">{field(w::name_(), "text", name)}{amount_field(w::usual_amount(), amount)}</div>{pick(w::category(), category, cats)} }.into_any(), w::add_button(), None, move || {
            let q = Quick { name: name_of(name)?, amount: amount_of(amount)?, category: category.get_untracked() };
            app.quick.update(|l| l.push(q));
            name.set(String::new());
            amount.set(String::new());
            Ok(())
        })}
    }
}
