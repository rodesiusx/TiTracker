//! The sheets that open over a page: add an entry, a planned item, a goal, and so on.
use crate::app::{App, Draft, Quick, Sheet, app};
use crate::pages::agreement_text;
use crate::words as w;
use leptos::html::Dialog;
use leptos::prelude::*;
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
        Sheet::Entry(d) => if d.edit.is_some() { "Edit" } else { "Add" },
        Sheet::Why => "Why this number",
        Sheet::ChangeAmount(_) => "Change amount",
        Sheet::Planned(None) => "Coming up",
        Sheet::Planned(Some(_)) => "Planned item",
        Sheet::Rates => "Saving and investing",
        Sheet::Goal(_) => "Goal",
        Sheet::Budget(_) => "Budget",
        Sheet::NewAccount => "New account",
        Sheet::Count(_) => "How much is there now?",
        Sheet::Quick => "Quick buttons",
        Sheet::Agreement => "The agreement",
    };
    let body = match sheet {
        Sheet::Entry(d) => view! { <EntryForm draft=d/> }.into_any(),
        Sheet::Why => why(app),
        Sheet::ChangeAmount(o) => change_amount(app, o),
        Sheet::Planned(o) => view! { <PlannedForm item=o/> }.into_any(),
        Sheet::Rates => rates(app),
        Sheet::Goal(id) => goal(app, id),
        Sheet::Budget(c) => budget(app, c),
        Sheet::NewAccount => new_account(app),
        Sheet::Count(id) => count(app, id),
        Sheet::Quick => view! { <QuickForm/> }.into_any(),
        Sheet::Agreement => agreement_text(),
    };
    view! {
        <dialog node_ref=node aria-labelledby="sheet-title"
            on:cancel=move |e: web_sys::Event| { e.prevent_default(); app.close() }
            on:click=move |e| if e.target() == e.current_target() { app.close() }>
            <div class="sheet">
                <div class="head"><h2 id="sheet-title">{title}</h2><button class="text" type="button" on:click=move |_| app.close()>"Close"</button></div>
                {body}
            </div>
        </dialog>
    }
}

// ---- small form parts ----

type Text = RwSignal<String>;

fn field(label: &'static str, kind: &'static str, value: Text) -> AnyView {
    view! { <label class="field"><span>{label}</span><input type=kind dir="auto" autocomplete="off" prop:value=value on:input=move |e| value.set(event_target_value(&e))/></label> }.into_any()
}
fn amount_field(label: &'static str, value: Text) -> AnyView {
    view! { <label class="field"><span>{label}</span><input type="text" inputmode="decimal" autocomplete="off" prop:value=value on:input=move |e| value.set(event_target_value(&e))/></label> }.into_any()
}
fn big_amount(value: Text) -> AnyView {
    view! { <input class="amount" type="text" inputmode="decimal" autocomplete="off" autofocus placeholder="0" aria-label="Amount" prop:value=value on:input=move |e| value.set(event_target_value(&e))/> }.into_any()
}
fn pick(label: &'static str, value: Text, options: Vec<(String, String)>) -> AnyView {
    view! {
        <label class="field"><span>{label}</span>
            <select on:change=move |e| value.set(event_target_value(&e))>
                {options.into_iter().map(|(id, name)| { let mine = id.clone(); view! { <option value=id selected=move || value.get() == mine>{name}</option> } }).collect_view()}
            </select>
        </label>
    }.into_any()
}
fn problem(text: RwSignal<&'static str>) -> AnyView {
    view! { <p class="over" role="alert">{move || text.get()}</p> }.into_any()
}
/// A form with its error line and its button. `save` returns what is wrong, or nothing.
fn form(fields: AnyView, button: &'static str, extra: Option<AnyView>, save: impl Fn() -> Result<(), &'static str> + 'static) -> AnyView {
    let wrong = RwSignal::new("");
    view! {
        <form novalidate on:submit=move |e| { e.prevent_default(); if let Err(t) = save() { wrong.set(t) } }>
            {fields}
            {problem(wrong)}
            <div class="choices"><button class="main" type="submit">{button}</button>{extra}</div>
        </form>
    }.into_any()
}

const NEED_AMOUNT: &str = "Type an amount, like 20 or 12.50.";
const NEED_NAME: &str = "Type a name.";

fn amount_of(t: Text) -> Result<Cents, &'static str> {
    parse_amount(&t.get_untracked()).filter(|c| *c > 0).ok_or(NEED_AMOUNT)
}
fn name_of(t: Text) -> Result<String, &'static str> {
    let s = t.get_untracked().trim().to_string();
    if s.is_empty() { Err(NEED_NAME) } else { Ok(s) }
}
fn plain(c: Cents) -> String {
    money(c).replace(',', "")
}
fn some(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}
fn accounts(b: &Book, only: Option<Use>) -> Vec<(String, String)> {
    b.accounts.iter().filter(|a| only.is_none_or(|u| a.usage == u)).map(|a| (a.id.clone(), a.name.clone())).collect()
}
fn categories(b: &Book, income: bool) -> Vec<(String, String)> {
    b.categories.iter().filter(|c| c.income == income || c.id == "other").map(|c| (c.id.clone(), c.name.clone())).collect()
}

// ---- add or change an entry ----

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Expense,
    Income,
    Move,
    Debt,
}

#[component]
fn EntryForm(draft: Draft) -> impl IntoView {
    let app = app();
    let book = app.book.get_untracked();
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
    let usage = |id: &str| book.account(id).map(|a| a.usage);
    let last_used = book.entries.iter().rev().find(|e| matches!(e.kind, Kind::Expense | Kind::Income) && e.planned.is_none() && usage(&e.account) == Some(Use::Spend)).map(|e| e.account.clone());
    let default_account = last_used.or_else(|| book.accounts.first().map(|a| a.id.clone())).unwrap_or_default();
    let default_to = book.accounts.iter().find(|a| a.usage == Use::Save).or(book.accounts.get(1)).map_or(String::new(), |a| a.id.clone());
    let from = |f: fn(&Entry) -> Option<String>, other: Option<String>, last: &str| RwSignal::new(old.as_ref().and_then(f).or(other).unwrap_or(last.into()));
    let amount = from(|e| Some(plain(e.amount)), draft.amount.map(plain), "");
    let name = from(|e| Some(e.name.clone()), None, "");
    let account = from(|e| Some(e.account.clone()), draft.account, &default_account);
    let to = from(|e| e.to.clone(), draft.to, &default_to);
    let category = from(|e| e.category.clone(), None, if kind == Kind::Income { "salary" } else { "food" });
    let date = from(|e| Some(e.date.to_string()), draft.date.map(|d| d.to_string()), &app.day.get_untracked().min(today).to_string());
    let note = from(|e| Some(e.note.clone()), None, "");
    let goal = from(|e| e.goal.clone(), None, "");
    let who_now = old.as_ref().and_then(|e| e.person.as_ref()).and_then(|p| book.people.iter().find(|x| x.id == *p)).map(|p| p.name.clone());
    let who = RwSignal::new(who_now.or(draft.person).unwrap_or_default());
    let pay_back = RwSignal::new(String::new());
    let counts = RwSignal::new(old.as_ref().is_none_or(|e| e.counts || e.kind != Kind::Income));
    let chose_category = RwSignal::new(old.is_some());

    // The category follows the last entry with the same name.
    let guess = move |text: String| {
        let typed = text.trim().to_lowercase();
        if !chose_category.get_untracked() && typed.chars().count() >= 2 {
            let income = tab.get_untracked() == Tab::Income;
            app.book.with_untracked(|b| {
                let same = |e: &&Entry| (e.kind == Kind::Income) == income && e.category.is_some() && e.name.to_lowercase().starts_with(&typed);
                if let Some(c) = b.entries.iter().rev().find(same).and_then(|e| e.category.clone()) {
                    category.set(c);
                }
            });
        }
        name.set(text);
    };
    let tab_button = move |t: Tab, text: &'static str| view! {
        <button type="button" aria-pressed=move || (tab.get() == t).to_string() on:click=move |_| {
            tab.set(t);
            if !chose_category.get_untracked() { category.set(if t == Tab::Income { "salary".into() } else { "food".into() }) }
        }>{text}</button>
    };
    let debt_button = move |k: Kind, text: &'static str| view! { <button type="button" aria-pressed=move || (debt.get() == k).to_string() on:click=move |_| debt.set(k)>{text}</button> };
    let names: Vec<_> = { let mut n: Vec<_> = book.entries.iter().filter(|e| !e.name.is_empty()).map(|e| e.name.clone()).collect(); n.sort(); n.dedup(); n };
    let people: Vec<_> = book.people.iter().map(|p| p.name.clone()).collect();
    let quick = move || (tab.get() == Tab::Expense && !chose_category.get()).then(|| view! {
        <div class="quick">
            {app.quick.get().into_iter().map(|q| view! {
                <button type="button" on:click=move |_| {
                    if amount.get_untracked().is_empty() { amount.set(plain(q.amount)) }
                    name.set(q.name.clone());
                    category.set(q.category.clone());
                }>{q.name.clone()}</button>
            }).collect_view()}
            <button type="button" class="text" on:click=move |_| app.open(Sheet::Quick)>"Edit"</button>
        </div>
    });
    let all = book.clone();
    let rest = move || {
        let b = &all;
        let name_field = view! {
            <label class="field"><span>"Name"</span><input type="text" dir="auto" list="names" autocomplete="off" maxlength="60" prop:value=name on:input=move |e| guess(event_target_value(&e))/></label>
        };
        match tab.get() {
            Tab::Move => view! {
                {pick("From", account, accounts(b, None))}
                {pick("To", to, accounts(b, None))}
                {(!b.goals.is_empty()).then(|| pick("For a goal", goal, [(String::new(), "None".into())].into_iter().chain(b.goals.iter().map(|g| (g.id.clone(), g.name.clone()))).collect()))}
            }.into_any(),
            Tab::Debt => view! {
                <div class="choices wrap">{debt_button(Kind::Lent, "I lent")}{debt_button(Kind::Borrowed, "I borrowed")}{debt_button(Kind::GotBack, "They paid me back")}{debt_button(Kind::PaidBack, "I paid back")}</div>
                <label class="field"><span>"Who"</span><input type="text" dir="auto" list="people" autocomplete="off" maxlength="40" prop:value=who on:input=move |e| who.set(event_target_value(&e))/></label>
                {pick("Account", account, accounts(b, Some(Use::Spend)))}
                {move || matches!(debt.get(), Kind::Lent | Kind::Borrowed).then(|| field("Pay back by (optional)", "date", pay_back))}
            }.into_any(),
            t => view! {
                {name_field}
                {pick("Account", account, accounts(b, None))}
                <div on:change=move |_| chose_category.set(true)>{pick("Category", category, categories(b, t == Tab::Income))}</div>
                {(t == Tab::Income).then(|| view! {
                    <label class="tick"><input type="checkbox" prop:checked=counts on:change=move |e| counts.set(event_target_checked(&e))/>"Counts for saving"</label>
                })}
            }.into_any(),
        }
    };
    let editing = old.clone();
    let save = move || -> Result<(), &'static str> {
        let cents = amount_of(amount)?;
        let day = Day::parse(&date.get_untracked()).ok_or("Choose a date.")?;
        if day < Day::new(2000, 1, 1) {
            return Err("Choose a date after the year 2000.");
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
        let text = if typed.is_empty() { b.categories.iter().find(|c| Some(&c.id) == cat.as_ref()).map_or(String::new(), |c| c.name.clone()) } else { typed };
        if day > today {
            if !matches!(t, Tab::Expense | Tab::Income) || editing.is_some() {
                return Err("Choose today or a day before.");
            }
            let id = app.new_id();
            app.close();
            app.change("We will ask you on that day.", |b| b.rules.push(Rule {
                id, income, name: text, amount: cents, account: from, category: cat, unit: None, every: 1, start: day, end: None, counts: income && counts.get_untracked(), made_on: today,
            }));
            return Ok(());
        }
        let goal_id = if kind == Kind::Move { some(goal.get_untracked()) } else { None };
        if kind == Kind::Move {
            if from == into {
                return Err("Choose two different accounts.");
            }
            let holds = |id: &str| b.goals.iter().any(|g| Some(&g.id) == goal_id.as_ref() && g.account == id);
            if goal_id.is_some() && !holds(&from) && !holds(&into) {
                return Err("This goal is in another account.");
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
                    let id = app.new_id();
                    new_person = Some(Person { id: id.clone(), name: n, due });
                    person = Some((id, due));
                }
            }
        }
        let e = Entry {
            id: editing.as_ref().map_or_else(|| app.new_id(), |e| e.id.clone()),
            kind, amount: cents, date: day, account: from,
            to: (kind == Kind::Move).then_some(into),
            category: cat, name: if kind.is_debt() || kind == Kind::Move { String::new() } else { text },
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
        if after.accounts.iter().any(|a| after.goals.iter().any(|g| g.account == a.id) && after.not_assigned(&a.id, last) < 0) {
            return Err("Your goals hold more than that account would have. Choose the goal this money comes from.");
        }
        app.close();
        app.day.set(day.max(app.now.get_untracked().period.from));
        app.change(if editing.is_some() { "Saved" } else { "Added" }, move |b| {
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
        view! {
            <button type="button" on:click=move |_| {
                let e = e.clone();
                app.close();
                app.change("Deleted", move |b| b.entries.retain(|x| x.id != e.id));
            }>"Delete"</button>
        }.into_any()
    });
    let fields = view! {
        {big_amount(amount)}
        {(!fixed).then(|| view! { <div class="choices tabs">{tab_button(Tab::Expense, "Expense")}{tab_button(Tab::Income, "Income")}{tab_button(Tab::Move, "Move")}{tab_button(Tab::Debt, "Debt")}</div> })}
        {quick}
        {(!fixed).then_some(rest)}
        <div class="two">{field("Date", "date", date)}{field("Note", "text", note)}</div>
        <datalist id="names">{names.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
        <datalist id="people">{people.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
    }.into_any();
    form(fields, if old.is_some() { "Save" } else { "Add" }, delete, save)
}

// ---- the other sheets ----

fn why(app: App) -> AnyView {
    let v = app.now.get_untracked();
    let line = |name: &'static str, c: Cents, last: bool| view! { <div class="row" class:total=last><span class="what">{name}</span><span class="sum">{money(c)}</span></div> };
    view! {
        {line("In your accounts", v.spendable, false)}
        {line("Bills still to come", -v.planned_left, false)}
        {line("Debts to pay back", -v.debts_due, false)}
        {line("To set aside", -v.reserved, false)}
        {line("Free", v.free, true)}
        {(v.borrowed > 0).then(|| view! { <p class="sub">{w::borrowed_part(v.borrowed)}</p> })}
    }.into_any()
}

fn change_amount(app: App, o: Occurrence) -> AnyView {
    let amount = RwSignal::new(plain(o.amount));
    let fields = view! { {big_amount(amount)}<p class="hint"><bdi>{o.name.clone()}</bdi></p> }.into_any();
    form(fields, "Add", None, move || {
        let c = amount_of(amount)?;
        app.close();
        app.answer(&o, Some(c));
        Ok(())
    })
}

#[component]
fn PlannedForm(item: Option<Occurrence>) -> impl IntoView {
    let app = app();
    let b = app.book.get_untracked();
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
    let unit = text(|r| match r.unit { None => "", Some(Unit::Day) => "day", Some(Unit::Week) => "week", Some(Unit::Month) => "month", Some(Unit::Year) => "year" }.into(), "");
    let every = text(|r| r.every.to_string(), "1");
    let kind = move |v: bool, t: &'static str| view! { <button type="button" aria-pressed=move || (income.get() == v).to_string() on:click=move |_| { income.set(v); category.set(if v { "salary".into() } else { "bills".into() }) }>{t}</button> };
    let units = [("", "Only once"), ("day", "Days"), ("week", "Weeks"), ("month", "Months"), ("year", "Years")].map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    let cats = b.clone();
    let fields = view! {
        {big_amount(amount)}
        {rule.is_none().then(|| view! { <div class="choices tabs">{kind(false, "Expense")}{kind(true, "Income")}</div> })}
        {field("Name", "text", name)}
        {(!answered).then(|| view! {
            {field("First date", "date", start)}
            <div class="two">{pick("Repeats", unit, units)}{move || (!unit.get().is_empty()).then(|| view! { <label class="field"><span>"Every"</span><input type="number" min="1" max="99" prop:value=every on:input=move |e| every.set(event_target_value(&e))/></label> })}</div>
        })}
        <div class="two">{pick("Account", account, accounts(&b, None))}{move || pick("Category", category, categories(&cats, income.get()))}</div>
    }.into_any();
    let extra = item.map(|o| {
        let id = o.rule.clone();
        view! {
            <button type="button" on:click=move |_| { app.close(); app.answer(&o, None) }>"Not this time"</button>
            <button type="button" on:click=move |_| {
                let id = id.clone();
                app.close();
                // Days that were answered stay. The rest stops.
                app.change("Deleted", move |b| {
                    let last = b.answers.iter().filter_map(|a| a.occurrence.strip_prefix(&format!("{id}:")).and_then(Day::parse)).max();
                    match last {
                        Some(d) => b.rules.iter_mut().filter(|r| r.id == id).for_each(|r| r.end = Some(d)),
                        None => b.rules.retain(|r| r.id != id),
                    }
                });
            }>"Delete"</button>
        }.into_any()
    });
    form(fields, if rule.is_some() { "Save" } else { "Add" }, extra, move || {
        let cents = amount_of(amount)?;
        let name = name_of(name)?;
        let start = Day::parse(&start.get_untracked()).filter(|d| *d >= Day::new(2000, 1, 1)).ok_or("Choose a date.")?;
        let every = every.get_untracked().parse::<u32>().ok().filter(|n| (1..=99).contains(n)).ok_or("Choose a number from 1 to 99.")?;
        let new = Rule {
            id: rule.as_ref().map_or_else(|| app.new_id(), |r| r.id.clone()),
            income: income.get_untracked(), name, amount: cents, account: account.get_untracked(), category: Some(category.get_untracked()),
            unit: match unit.get_untracked().as_str() { "day" => Some(Unit::Day), "week" => Some(Unit::Week), "month" => Some(Unit::Month), "year" => Some(Unit::Year), _ => None },
            every, start, end: rule.as_ref().and_then(|r| r.end),
            counts: income.get_untracked(), made_on: rule.as_ref().map_or(today, |r| r.made_on),
        };
        app.asked_unusual.set(true);
        app.close();
        app.change(if rule.is_some() { "Saved" } else { "We will ask you on that day." }, move |b| match b.rules.iter_mut().find(|r| r.id == new.id) {
            Some(r) => *r = new,
            None => b.rules.push(new),
        });
        Ok(())
    })
}

fn rates(app: App) -> AnyView {
    let now = app.book.with_untracked(|b| b.rate(app.today.get_untracked()));
    let (save, invest) = (RwSignal::new(now.save.to_string()), RwSignal::new(now.invest.to_string()));
    let part = |label: &'static str, v: Text| view! {
        {amount_field(label, v)}
        <div class="choices">{[0, 5, 10, 20].map(|n| view! { <button type="button" aria-pressed=move || (v.get() == n.to_string()).to_string() on:click=move |_| v.set(n.to_string())>{if n == 0 { "Off".into() } else { format!("{n}%") }}</button> }).collect_view()}</div>
    };
    let fields = view! { <p class="hint">"A share of each income, set aside on the day it comes in."</p>{part("Save, %", save)}{part("Invest, %", invest)} }.into_any();
    form(fields, "Save", None, move || {
        let n = |t: Text| t.get_untracked().trim().parse::<i64>().ok().filter(|n| (0..=100).contains(n)).ok_or("Type a whole number from 0 to 100.");
        let (save, invest) = (n(save)?, n(invest)?);
        if save + invest > 100 {
            return Err("Together they can be 100 at most.");
        }
        let from = app.today.get_untracked();
        app.close();
        app.change("Saved", move |b| {
            b.rates.retain(|r| r.from != from);
            b.rates.push(Rate { from, save, invest });
        });
        Ok(())
    })
}

fn goal(app: App, id: Option<String>) -> AnyView {
    let b = app.book.get_untracked();
    let places = accounts(&b, Some(Use::Save));
    if places.is_empty() {
        return view! { <p class="hint">"A goal lives inside a Save account. Make one first."</p><div class="choices"><button class="main" on:click=move |_| app.open(Sheet::NewAccount)>"New account"</button></div> }.into_any();
    }
    let old = id.and_then(|id| b.goals.iter().find(|g| g.id == id).cloned());
    let text = |f: fn(&Goal) -> String, other: &str| RwSignal::new(old.as_ref().map_or(other.into(), f));
    let (name, target) = (text(|g| g.name.clone(), ""), text(|g| plain(g.target), ""));
    let date = text(|g| g.date.map_or(String::new(), |d| d.to_string()), "");
    let place = text(|g| g.account.clone(), &places[0].0);
    let fields = view! { {field("Name", "text", name)}{amount_field("Target", target)}{field("By (optional)", "date", date)}{old.is_none().then(|| pick("Account", place, places))} }.into_any();
    let extra = old.clone().map(|g| view! { <button type="button" on:click=move |_| {
        let id = g.id.clone();
        app.close();
        app.change("Deleted", move |b| {
            b.goals.retain(|x| x.id != id);
            b.entries.iter_mut().filter(|e| e.goal.as_ref() == Some(&id)).for_each(|e| e.goal = None);
        });
    }>"Delete"</button> }.into_any());
    form(fields, "Save", extra, move || {
        let g = Goal { name: name_of(name)?, target: amount_of(target)?, date: Day::parse(&date.get_untracked()), account: place.get_untracked(),
            id: old.as_ref().map_or_else(|| app.new_id(), |g| g.id.clone()) };
        app.close();
        app.change("Saved", move |b| match b.goals.iter_mut().find(|x| x.id == g.id) { Some(x) => *x = g, None => b.goals.push(g) });
        Ok(())
    })
}

fn budget(app: App, cat: Option<String>) -> AnyView {
    let b = app.book.get_untracked();
    let old = cat.and_then(|c| b.budgets.iter().find(|x| x.category == c).cloned());
    let free: Vec<_> = categories(&b, false).into_iter().filter(|c| !b.budgets.iter().any(|x| x.category == c.0)).collect();
    let category = RwSignal::new(old.as_ref().map(|o| o.category.clone()).or(free.first().map(|f| f.0.clone())).unwrap_or_default());
    let limit = RwSignal::new(old.as_ref().map_or(String::new(), |o| plain(o.amount)));
    let many = old.is_none() && b.budgets.len() >= 3;
    let title = old.as_ref().map(|o| b.categories.iter().find(|c| c.id == o.category).map_or(String::new(), |c| c.name.clone()));
    let fields = view! {
        {many.then(|| view! { <p class="hint">"One to three budgets usually work better."</p> })}
        {match title { Some(t) => view! { <p class="hint">{t}</p> }.into_any(), None => pick("Category", category, free) }}
        {amount_field("Limit for a month", limit)}
    }.into_any();
    let extra = old.map(|o| view! { <button type="button" on:click=move |_| { let c = o.category.clone(); app.close(); app.change("Deleted", move |b| b.budgets.retain(|x| x.category != c)) }>"Delete"</button> }.into_any());
    form(fields, "Save", extra, move || {
        let x = Budget { category: category.get_untracked(), amount: amount_of(limit)? };
        app.close();
        app.change("Saved", move |b| match b.budgets.iter_mut().find(|y| y.category == x.category) { Some(y) => *y = x, None => b.budgets.push(x) });
        Ok(())
    })
}

fn new_account(app: App) -> AnyView {
    let (name, opening, usage) = (RwSignal::new(String::new()), RwSignal::new("0".to_string()), RwSignal::new("save".to_string()));
    let uses = [("spend", "Spend"), ("save", "Save"), ("invest", "Invest")].map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    let fields = view! { {field("Name", "text", name)}{pick("Use", usage, uses)}{amount_field("What is in it now", opening)} }.into_any();
    form(fields, "Add", None, move || {
        let a = Account {
            name: name_of(name)?, opening: parse_amount(&opening.get_untracked()).ok_or(NEED_AMOUNT)?, id: app.new_id(),
            usage: match usage.get_untracked().as_str() { "spend" => Use::Spend, "save" => Use::Save, _ => Use::Invest },
        };
        app.close();
        app.change("Added", move |b| b.accounts.push(a));
        Ok(())
    })
}

fn count(app: App, id: String) -> AnyView {
    let today = app.today.get_untracked();
    let (now, invest) = app.book.with_untracked(|b| (b.balance(&id, today), b.account(&id).is_some_and(|a| a.usage == Use::Invest)));
    let amount = RwSignal::new(String::new());
    let fields = view! { {big_amount(amount)}<p class="hint">{format!("The app has {}. The difference is saved as a {}.", money(now), if invest { "change of value" } else { "correction" })}</p> }.into_any();
    form(fields, "Save", None, move || {
        let real = parse_amount(&amount.get_untracked()).ok_or(NEED_AMOUNT)?;
        app.close();
        let kind = match (invest, real > now) { (true, true) => Kind::ValueUp, (true, false) => Kind::ValueDown, (false, true) => Kind::FixUp, (false, false) => Kind::FixDown };
        if real == now {
            app.say("It is the same.", None);
        } else {
            let e = Entry { id: app.new_id(), ..Entry::new(kind, (real - now).abs(), today, &id, "") };
            app.change("Saved", move |b| b.entries.push(e));
        }
        Ok(())
    })
}

#[component]
fn QuickForm() -> impl IntoView {
    let app = app();
    let (name, amount, category) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new("food".to_string()));
    let cats = app.book.with_untracked(|b| categories(b, false));
    view! {
        {move || app.quick.get().into_iter().enumerate().map(|(i, q)| view! {
            <div class="row"><span class="what"><bdi class="name">{q.name.clone()}</bdi><span class="sub">{money(q.amount)}</span></span>
                <button type="button" class="text" aria-label=format!("Delete {}", q.name) on:click=move |_| app.quick.update(|l| { l.remove(i); })>"Delete"</button></div>
        }).collect_view()}
        {form(view! { <div class="two">{field("Name", "text", name)}{amount_field("Usual amount", amount)}</div>{pick("Category", category, cats)} }.into_any(), "Add a button", None, move || {
            let q = Quick { name: name_of(name)?, amount: amount_of(amount)?, category: category.get_untracked() };
            app.quick.update(|l| l.push(q));
            name.set(String::new());
            amount.set(String::new());
            Ok(())
        })}
    }
}
