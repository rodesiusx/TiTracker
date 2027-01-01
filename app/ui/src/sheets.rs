//! The sheets that open over a page: add an entry, a planned item, a goal, and so on.
use crate::app::{App, Draft, Extra, Sheet, app};
use crate::device::new_id;
use crate::pages::agreement_text;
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
        Sheet::Entry(d) if d.edit.is_some() => w::EDIT,
        Sheet::Entry(Draft { kind: Some(Kind::Move), .. }) => w::MOVE_MONEY,
        Sheet::Entry(Draft { kind: Some(_), .. }) => w::DEBT,
        Sheet::Entry(_) => w::ADD_EXPENSE,
        Sheet::Why => w::WHY,
        Sheet::ChangeAmount(_) => w::CHANGE_AMOUNT,
        Sheet::Planned(None) => w::ADD_BILL,
        Sheet::Planned(Some(_)) => w::BILL,
        Sheet::Goal(_) => w::GOAL,
        Sheet::Budget(_) => w::BUDGET,
        Sheet::NewAccount(_) => w::NEW_ACCOUNT,
        Sheet::EditAccount(_) => w::ACCOUNT,
        Sheet::Categories => w::CATEGORIES,
        Sheet::Count(_) => w::HOW_MUCH_NOW,
        Sheet::Quick => w::QUICK,
        Sheet::Agreement => w::THE_AGREEMENT,
    };
    let title = RwSignal::new(title);
    let body = match sheet {
        Sheet::Entry(d) => view! { <EntryForm draft=d title/> }.into_any(),
        Sheet::Why => why(app),
        Sheet::ChangeAmount(o) => change_amount(app, o),
        Sheet::Planned(o) => view! { <PlannedForm item=o/> }.into_any(),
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
                <div class="head"><h2 id="sheet-title">{title}</h2><button class="text" type="button" on:click=move |_| app.close()>{w::CLOSE}</button></div>
                {body}
            </div>
        </dialog>
    }
}

// ---- small form parts ----

type Text = RwSignal<String>;

pub fn field(label: &'static str, kind: &'static str, value: Text) -> AnyView {
    view! { <label class="field"><span>{label}</span><input type=kind dir="auto" autocomplete="off" prop:value=value on:input=move |e| value.set(event_target_value(&e))/></label> }.into_any()
}
fn amount_field(label: &'static str, value: Text) -> AnyView {
    view! { <label class="field"><span>{label}</span><input type="text" inputmode="decimal" autocomplete="off" prop:value=value on:input=move |e| value.set(event_target_value(&e))/></label> }.into_any()
}
fn big_amount(value: Text) -> AnyView {
    view! { <input class="amount" type="text" inputmode="decimal" autocomplete="off" autofocus placeholder="0" aria-label=w::AMOUNT prop:value=value on:input=move |e| value.set(event_target_value(&e))/> }.into_any()
}
pub fn pick(label: &'static str, value: Text, options: Vec<(String, String)>) -> AnyView {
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
            <button class="main full" type="submit">{button}</button>
            {extra.map(|x| view! { <div class="choices">{x}</div> })}
        </form>
    }.into_any()
}


fn amount_of(t: Text) -> Result<Cents, &'static str> {
    parse_amount(&t.get_untracked()).filter(|c| *c > 0).ok_or(w::NEED_AMOUNT)
}
fn name_of(t: Text) -> Result<String, &'static str> {
    let s = t.get_untracked().trim().to_string();
    if s.is_empty() { Err(w::NEED_NAME) } else { Ok(s) }
}
fn plain(c: Cents) -> String {
    money(c).replace(',', "")
}
fn some(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}
/// Hidden ones are left out, except `now`, the one already chosen.
fn accounts(b: &Book, only: Option<Use>, now: &str) -> Vec<(String, String)> {
    b.accounts.iter().filter(|a| !a.archived || a.id == now).filter(|a| only.is_none_or(|u| a.usage == u)).map(|a| (a.id.clone(), a.name.clone())).collect()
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

#[component]
fn EntryForm(draft: Draft, title: RwSignal<&'static str>) -> impl IntoView {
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
    let date = from(|e| Some(e.date.to_string()), draft.date.map(|d| d.to_string()), &app.day.get_untracked().min(today).to_string());
    let note = from(|e| Some(e.note.clone()), None, "");
    let goal = from(|e| e.goal.clone(), None, "");
    let who_now = old.as_ref().and_then(|e| e.person.as_ref()).and_then(|p| book.people.iter().find(|x| x.id == *p)).map(|p| p.name.clone());
    let who = RwSignal::new(who_now.or(draft.person).unwrap_or_default());
    let pay_back = RwSignal::new(String::new());
    let counts = RwSignal::new(old.as_ref().is_none_or(|e| e.counts || e.kind != Kind::Income));
    let chose_category = RwSignal::new(old.is_some());
    // Expense and Income show their details in one line until it is tapped.
    let open_line = RwSignal::new(old.is_some());
    let else_ = RwSignal::new(old.is_some() && !matches!(kind, Kind::Expense));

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
        <div class="quick">{app.quick.get().into_iter().map(|q| view! {
            <button type="button" on:click=move |_| {
                if amount.get_untracked().is_empty() { amount.set(plain(q.amount)) }
                name.set(q.name.clone());
                category.set(q.category.clone());
            }>{q.name.clone()}</button>
        }).collect_view()}</div>
    });
    let day = move || Day::parse(&date.get());
    let all = book.clone();
    let has_goals = app.has(Extra::Goals) && !book.goals.is_empty();
    let rest = move || {
        let b = &all;
        match tab.get() {
            Tab::Move => view! {
                {pick(w::FROM, account, accounts(b, None, &account.get_untracked()))}
                {pick(w::TO, to, accounts(b, None, &to.get_untracked()))}
                {has_goals.then(|| pick(w::FOR_GOAL, goal, [(String::new(), w::NONE.into())].into_iter().chain(b.goals.iter().map(|g| (g.id.clone(), g.name.clone()))).collect()))}
                {field(w::DATE, "date", date)}
            }.into_any(),
            Tab::Debt => view! {
                <div class="choices wrap">{debt_button(Kind::Lent, w::I_LENT)}{debt_button(Kind::Borrowed, w::I_BORROWED)}{debt_button(Kind::GotBack, w::THEY_PAID)}{debt_button(Kind::PaidBack, w::I_PAID)}</div>
                <label class="field"><span>{w::WHO}</span><input type="text" dir="auto" list="people" autocomplete="off" maxlength="40" prop:value=who on:input=move |e| who.set(event_target_value(&e))/></label>
                {pick(w::ACCOUNT, account, accounts(b, Some(Use::Spend), &account.get_untracked()))}
                <div class="two">{field(w::DATE, "date", date)}{move || matches!(debt.get(), Kind::Lent | Kind::Borrowed).then(|| field(w::PAY_BACK_BY, "date", pay_back))}</div>
            }.into_any(),
            t => {
                let income = t == Tab::Income;
                let (places, cats) = (accounts(b, None, &account.get_untracked()), categories(b, income, &category.get_untracked()));
                let find = |list: &[(String, String)], id: &str| list.iter().find(|x| x.0 == id).map_or(String::new(), |x| x.1.clone());
                let details = move || if open_line.get() {
                    view! {
                        {field(w::DATE, "date", date)}
                        {pick(w::ACCOUNT, account, places.clone())}
                        <div on:change=move |_| chose_category.set(true)>{pick(w::CATEGORY, category, cats.clone())}</div>
                        {field(w::NOTE, "text", note)}
                        {(income && (app.has(Extra::Saving) || app.has(Extra::Investing))).then(|| view! {
                            <label class="tick"><input type="checkbox" prop:checked=counts on:change=move |e| counts.set(event_target_checked(&e))/>{w::COUNTS}</label>
                        })}
                    }.into_any()
                } else {
                    let text = w::chosen(income, day(), today, &find(&places, &account.get()), &find(&cats, &category.get()));
                    view! { <button type="button" class="row chosen" on:click=move |_| open_line.set(true)><span class="what sub">{text}</span><span class="sum in">{w::CHANGE}</span></button> }.into_any()
                };
                view! {
                    <label class="field"><span>{w::NAME}</span><input type="text" dir="auto" list="names" autocomplete="off" maxlength="60" prop:value=name on:input=move |e| guess(event_target_value(&e))/></label>
                    {quick}
                    {details}
                }.into_any()
            }
        }
    };
    let editing = old.clone();
    let save = move || -> Result<(), &'static str> {
        let cents = amount_of(amount)?;
        let day = Day::parse(&date.get_untracked()).ok_or(w::NEED_DATE)?;
        if day < Day::new(2000, 1, 1) {
            return Err(w::NEED_LATE_DATE);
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
                return Err(w::NEED_PAST_DATE);
            }
            let id = new_id();
            app.close();
            app.change(w::WILL_ASK, |b| b.rules.push(Rule {
                id, income, name: text, amount: cents, account: from, category: cat, unit: None, every: 1, start: day, end: None, counts: income && counts.get_untracked(), made_on: today,
            }));
            return Ok(());
        }
        let goal_id = if kind == Kind::Move { some(goal.get_untracked()) } else { None };
        if kind == Kind::Move {
            if from == into {
                return Err(w::NEED_TWO_ACCOUNTS);
            }
            let holds = |id: &str| b.goals.iter().any(|g| Some(&g.id) == goal_id.as_ref() && g.account == id);
            if goal_id.is_some() && !holds(&from) && !holds(&into) {
                return Err(w::GOAL_ELSEWHERE);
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
        if app.has(Extra::Goals) && after.accounts.iter().any(|a| after.goals.iter().any(|g| g.account == a.id) && after.not_assigned(&a.id, last) < 0) {
            return Err(w::GOALS_HOLD_MORE);
        }
        app.close();
        app.day.set(day.max(app.now.get_untracked().period.from));
        app.change(if editing.is_some() { w::SAVED } else { w::ADDED }, move |b| {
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
                app.change(w::DELETED, move |b| b.entries.retain(|x| x.id != e.id));
            }>{w::DELETE}</button>
        }.into_any()
    });
    let started = draft.kind.is_some();
    let other = move || (!fixed && !started).then(|| if else_.get() {
        view! { <div class="choices tabs">{tab_button(Tab::Expense, w::kind(Kind::Expense))}{tab_button(Tab::Income, w::INCOME)}{tab_button(Tab::Move, w::MOVE)}{tab_button(Tab::Debt, w::DEBT)}</div> }.into_any()
    } else {
        view! { <button type="button" class="text else" on:click=move |_| { else_.set(true); title.set(w::ADD) }>{w::SOMETHING_ELSE}</button> }.into_any()
    });
    let fields = view! {
        {big_amount(amount)}
        {move || else_.get().then_some(other)}
        {(!fixed).then_some(rest)}
        {fixed.then(|| field(w::DATE, "date", date))}
        <datalist id="names">{names.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
        <datalist id="people">{people.into_iter().map(|n| view! { <option value=n></option> }).collect_view()}</datalist>
    }.into_any();
    view! { {form(fields, w::SAVE, delete, save)}{move || (!else_.get()).then_some(other)} }
}

// ---- the other sheets ----

/// From the money in the accounts down to the number of today. Each group of lines adds up.
fn why(app: App) -> AnyView {
    let v = app.now.get_untracked();
    let line = |name: String, c: Cents, last: bool| view! { <div class="row" class:total=last><span class="what">{name}</span><span class="sum">{money(c)}</span></div> };
    let less = |name: &str, c: Cents| (c > 0).then(|| line(name.into(), -c, false));
    view! {
        {line(w::IN_ACCOUNTS_TO_SPEND.into(), v.spendable, false)}
        {less(w::BILLS_TO_COME, v.planned_left)}
        {less(w::DEBTS_TO_PAY, v.debts_due)}
        {less(w::TO_SET_ASIDE, v.reserved)}
        {line(w::until(v.period.to), v.free, true)}
        {(v.danger() == 0).then(|| view! {
            {(v.everyday > 0).then(|| line(w::BEFORE_TODAY.into(), v.free + v.everyday, false))}
            {line(w::divided(v.days_left), v.allowance, false)}
            {less(w::SPENT_TODAY, v.everyday)}
            {line(w::CAN_SPEND.into(), v.left_today().max(0), true)}
        })}
        {(v.borrowed > 0).then(|| view! { <p class="sub">{w::borrowed_part(v.borrowed)}</p> })}
        <p class="sub">{w::ROSE}</p>
    }.into_any()
}

fn change_amount(app: App, o: Occurrence) -> AnyView {
    let amount = RwSignal::new(plain(o.amount));
    let fields = view! { {big_amount(amount)}<p class="hint"><bdi>{o.name.clone()}</bdi></p> }.into_any();
    form(fields, w::ADD, None, move || {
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
    let unit = text(|r| w::unit(r.unit).into(), "month");
    let every = text(|r| r.every.to_string(), "1");
    let units = w::REPEAT.map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    let open_line = RwSignal::new(false);
    let cats = b.clone();
    let places = accounts(&b, None, &account.get_untracked());
    let fields = view! {
        {big_amount(amount)}
        {field(w::NAME, "text", name)}
        {(!answered).then(|| view! { <div class="two">{field(w::ITS_DAY, "date", start)}{pick(w::REPEATS, unit, units)}</div> })}
        {move || {
            let (places, cats) = (places.clone(), categories(&cats, income.get(), &category.get_untracked()));
            let find = |list: &[(String, String)], id: &str| list.iter().find(|x| x.0 == id).map_or(String::new(), |x| x.1.clone());
            if open_line.get() {
                view! {
                    {move || (!answered && !unit.get().is_empty()).then(|| amount_field(w::EVERY_N, every))}
                    {(!answered).then(|| view! { <label class="tick"><input type="checkbox" prop:checked=income on:change=move |e| { let v = event_target_checked(&e); income.set(v); category.set(if v { "salary".into() } else { "bills".into() }) }/>{w::INCOME}</label> })}
                    {pick(w::ACCOUNT, account, places)}
                    {pick(w::CATEGORY, category, cats)}
                }.into_any()
            } else {
                let text = w::from_for(income.get(), &find(&places, &account.get()), &find(&cats, &category.get()));
                view! { <button type="button" class="row chosen" on:click=move |_| open_line.set(true)><span class="what sub">{text}</span><span class="sum in">{w::CHANGE}</span></button> }.into_any()
            }
        }}
    }.into_any();
    let extra = item.map(|o| {
        let id = o.rule.clone();
        view! {
            <button type="button" on:click=move |_| { app.close(); app.answer(&o, None) }>{w::NOT_THIS_TIME}</button>
            <button type="button" on:click=move |_| {
                let id = id.clone();
                app.close();
                // Days that were answered stay. The rest stops.
                app.change(w::DELETED, move |b| {
                    let last = b.answers.iter().filter_map(|a| a.occurrence.strip_prefix(&format!("{id}:")).and_then(Day::parse)).max();
                    match last {
                        Some(d) => b.rules.iter_mut().filter(|r| r.id == id).for_each(|r| r.end = Some(d)),
                        None => b.rules.retain(|r| r.id != id),
                    }
                });
            }>{w::DELETE}</button>
        }.into_any()
    });
    form(fields, if rule.is_some() { w::SAVE } else { w::ADD }, extra, move || {
        let cents = amount_of(amount)?;
        let name = name_of(name)?;
        let start = Day::parse(&start.get_untracked()).filter(|d| *d >= Day::new(2000, 1, 1)).ok_or(w::NEED_DATE)?;
        let every = every.get_untracked().parse::<u32>().ok().filter(|n| (1..=99).contains(n)).ok_or(w::NEED_1_99)?;
        let new = Rule {
            id: rule.as_ref().map_or_else(new_id, |r| r.id.clone()),
            income: income.get_untracked(), name, amount: cents, account: account.get_untracked(), category: Some(category.get_untracked()),
            unit: match unit.get_untracked().as_str() { "day" => Some(Unit::Day), "week" => Some(Unit::Week), "month" => Some(Unit::Month), "year" => Some(Unit::Year), _ => None },
            every, start, end: rule.as_ref().and_then(|r| r.end),
            counts: income.get_untracked(), made_on: rule.as_ref().map_or(today, |r| r.made_on),
        };
        app.asked_unusual.set(true);
        app.close();
        app.change(if rule.is_some() { w::SAVED } else { w::WILL_ASK }, move |b| match b.rules.iter_mut().find(|r| r.id == new.id) {
            Some(r) => *r = new,
            None => b.rules.push(new),
        });
        Ok(())
    })
}

fn goal(app: App, id: Option<String>) -> AnyView {
    let b = app.book.get_untracked();
    let places = accounts(&b, Some(Use::Save), "");
    if places.is_empty() {
        return view! { <p class="hint">{w::NO_SAVINGS}</p><div class="choices"><button class="main" on:click=move |_| app.open(Sheet::NewAccount(Use::Save))>{w::NEW_ACCOUNT}</button></div> }.into_any();
    }
    let old = id.and_then(|id| b.goals.iter().find(|g| g.id == id).cloned());
    let text = |f: fn(&Goal) -> String, other: &str| RwSignal::new(old.as_ref().map_or(other.into(), f));
    let (name, target) = (text(|g| g.name.clone(), ""), text(|g| plain(g.target), ""));
    let date = text(|g| g.date.map_or(String::new(), |d| d.to_string()), "");
    let place = text(|g| g.account.clone(), &places[0].0);
    let fields = view! { {field(w::NAME, "text", name)}{amount_field(w::TARGET, target)}{field(w::BY, "date", date)}{old.is_none().then(|| pick(w::ACCOUNT, place, places))} }.into_any();
    let extra = old.clone().map(|g| view! { <button type="button" on:click=move |_| {
        let id = g.id.clone();
        app.close();
        app.change(w::DELETED, move |b| {
            b.goals.retain(|x| x.id != id);
            b.entries.iter_mut().filter(|e| e.goal.as_ref() == Some(&id)).for_each(|e| e.goal = None);
        });
    }>{w::DELETE}</button> }.into_any());
    form(fields, w::SAVE, extra, move || {
        let g = Goal { name: name_of(name)?, target: amount_of(target)?, date: Day::parse(&date.get_untracked()), account: place.get_untracked(),
            id: old.as_ref().map_or_else(new_id, |g| g.id.clone()) };
        app.close();
        app.change(w::SAVED, move |b| match b.goals.iter_mut().find(|x| x.id == g.id) { Some(x) => *x = g, None => b.goals.push(g) });
        Ok(())
    })
}

fn budget(app: App, cat: Option<String>) -> AnyView {
    let b = app.book.get_untracked();
    let old = cat.and_then(|c| b.budgets.iter().find(|x| x.category == c).cloned());
    let free: Vec<_> = categories(&b, false, "").into_iter().filter(|c| !b.budgets.iter().any(|x| x.category == c.0)).collect();
    let category = RwSignal::new(old.as_ref().map(|o| o.category.clone()).or(free.first().map(|f| f.0.clone())).unwrap_or_default());
    let limit = RwSignal::new(old.as_ref().map_or(String::new(), |o| plain(o.amount)));
    let many = old.is_none() && b.budgets.len() >= 3;
    let title = old.as_ref().map(|o| b.categories.iter().find(|c| c.id == o.category).map_or(String::new(), |c| c.name.clone()));
    let fields = view! {
        {many.then(|| view! { <p class="hint">{w::FEW_BUDGETS}</p> })}
        {match title { Some(t) => view! { <p class="hint">{t}</p> }.into_any(), None => pick(w::CATEGORY, category, free) }}
        {amount_field(w::LIMIT, limit)}
    }.into_any();
    let extra = old.map(|o| view! { <button type="button" on:click=move |_| { let c = o.category.clone(); app.close(); app.change(w::DELETED, move |b| b.budgets.retain(|x| x.category != c)) }>{w::DELETE}</button> }.into_any());
    form(fields, w::SAVE, extra, move || {
        let x = Budget { category: category.get_untracked(), amount: amount_of(limit)? };
        app.close();
        app.change(w::SAVED, move |b| match b.budgets.iter_mut().find(|y| y.category == x.category) { Some(y) => *y = x, None => b.budgets.push(x) });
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
    let wanted = Extra::ALL[..3].iter().any(|e| app.has(e.0)) || usage.get_untracked() != "spend";
    wanted.then(|| pick(w::USE, usage, w::USES.map(|(a, b)| (a.to_string(), b.to_string())).to_vec()))
}

fn new_account(app: App, usage: Use) -> AnyView {
    let (name, opening, usage) = (RwSignal::new(String::new()), RwSignal::new("0".to_string()), RwSignal::new(use_id(usage)));
    let fields = view! { {field(w::NAME, "text", name)}{pick_use(app, usage)}{amount_field(w::IN_IT_NOW, opening)} }.into_any();
    form(fields, w::ADD, None, move || {
        let a = Account { name: name_of(name)?, opening: parse_amount(&opening.get_untracked()).ok_or(w::NEED_AMOUNT)?, id: new_id(), usage: use_of(usage), archived: false };
        app.close();
        app.change(w::ADDED, move |b| b.accounts.push(a));
        Ok(())
    })
}

fn edit_account(app: App, id: String) -> AnyView {
    let today = app.today.get_untracked();
    let Some((a, in_use)) = app.book.with_untracked(|b| b.account(&id).cloned().map(|a| (a, b.in_use(&id, today)))) else { return view! { <p>{w::NO_ACCOUNT}</p> }.into_any() };
    let (name, usage) = (RwSignal::new(a.name.clone()), RwSignal::new(use_id(a.usage)));
    let set = move |f: Box<dyn FnOnce(&mut Account)>| {
        app.close();
        app.change(w::SAVED, |b| if let Some(x) = b.accounts.iter_mut().find(|x| x.id == id) { f(x) });
    };
    let hide = {
        let set = set.clone();
        match in_use {
            _ if a.archived => view! { <button type="button" on:click=move |_| set.clone()(Box::new(|a| a.archived = false))>{w::SHOW_AGAIN}</button> }.into_any(),
            None => view! { <button type="button" on:click=move |_| set.clone()(Box::new(|a| a.archived = true))>{w::HIDE_ACCOUNT}</button> }.into_any(),
            Some(why) => {
                let why = match why { InUse::Money(c) => w::account_has_money(c), InUse::Plans => w::ACCOUNT_HAS_PLANS.into(), InUse::Last => w::ACCOUNT_IS_LAST.into() };
                let told = RwSignal::new(false);
                view! { <button type="button" on:click=move |_| told.set(true)>{w::HIDE_ACCOUNT}</button><p class="over" role="alert">{move || told.get().then(|| why.clone())}</p> }.into_any()
            }
        }
    };
    let last = in_use == Some(InUse::Last) || app.book.with_untracked(|b| !b.accounts.iter().any(|x| x.id != a.id && x.usage == Use::Spend && !x.archived));
    form(view! { {field(w::NAME, "text", name)}{pick_use(app, usage)} }.into_any(), w::SAVE, Some(hide), move || {
        let (name, usage) = (name_of(name)?, use_of(usage));
        if last && a.usage == Use::Spend && usage != Use::Spend {
            return Err(w::ACCOUNT_IS_LAST);
        }
        set.clone()(Box::new(move |a| { a.name = name; a.usage = usage }));
        Ok(())
    })
}

#[component]
fn CategoryForm() -> impl IntoView {
    let app = app();
    let (name, kind) = (RwSignal::new(String::new()), RwSignal::new("expense".to_string()));
    let taken = move |id: &str, n: &str| app.book.with_untracked(|b| b.categories.iter().any(|c| c.id != id && simple(&c.name) == simple(n)));
    let wrong = RwSignal::new("");
    let edit = move |id: &str, f: &dyn Fn(&mut Category)| app.change(w::SAVED, |b| b.categories.iter_mut().filter(|c| c.id == id).for_each(f));
    let list = move || app.book.with(|b| b.categories.iter().map(|c| {
        let (id, id2, old, hidden) = (c.id.clone(), c.id.clone(), c.name.clone(), c.archived);
        let rename = move |e| {
            let n = event_target_value(&e).trim().to_string();
            if n.is_empty() || n == old { return wrong.set(""); }
            if taken(&id, &n) { return wrong.set(w::NAME_TAKEN); }
            wrong.set("");
            edit(&id, &|c| c.name = n.clone());
        };
        let hide = (c.id != "other").then(|| view! { <button type="button" class="text" aria-label=format!("{} {}", if hidden { w::SHOW_AGAIN } else { w::HIDE }, c.name) on:click=move |_| edit(&id2, &|c| c.archived = !hidden)>{if hidden { w::SHOW_AGAIN } else { w::HIDE }}</button> });
        view! { <div class="row edit"><input type="text" dir="auto" maxlength="40" aria-label=w::NAME class:sub=hidden prop:value=c.name.clone() on:change=rename/>{hide}</div> }
    }).collect_view());
    view! {
        {list}
        {problem(wrong)}
        <h2 class="next">{w::NEW_CATEGORY}</h2>
        {form(view! { <div class="two">{field(w::NAME, "text", name)}{pick(w::FOR, kind, vec![("expense".into(), w::IS_EXPENSE.into()), ("income".into(), w::INCOME.into())])}</div> }.into_any(), w::ADD_CATEGORY, None, move || {
            let n = name_of(name)?;
            if taken("", &n) { return Err(w::NAME_TAKEN); }
            let c = Category { id: new_id(), name: n, income: kind.get_untracked() == "income", archived: false };
            app.change(w::ADDED, move |b| b.categories.push(c));
            name.set(String::new());
            Ok(())
        })}
    }
}

fn count(app: App, id: String) -> AnyView {
    let today = app.today.get_untracked();
    let (now, invest) = app.book.with_untracked(|b| (b.balance(&id, today), b.account(&id).is_some_and(|a| a.usage == Use::Invest)));
    let amount = RwSignal::new(String::new());
    let fields = view! { {big_amount(amount)}<p class="hint">{w::app_has(now, invest)}</p> }.into_any();
    form(fields, w::SAVE, None, move || {
        let real = parse_amount(&amount.get_untracked()).ok_or(w::NEED_AMOUNT)?;
        app.close();
        let kind = match (invest, real > now) { (true, true) => Kind::ValueUp, (true, false) => Kind::ValueDown, (false, true) => Kind::FixUp, (false, false) => Kind::FixDown };
        if real == now {
            app.say(w::THE_SAME, None);
        } else {
            let e = Entry { id: new_id(), ..Entry::new(kind, (real - now).abs(), today, &id, "") };
            app.change(w::SAVED, move |b| b.entries.push(e));
        }
        Ok(())
    })
}

#[component]
fn QuickForm() -> impl IntoView {
    let app = app();
    let (name, amount, category) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new("food".to_string()));
    let cats = app.book.with_untracked(|b| categories(b, false, ""));
    view! {
        {move || app.quick.get().into_iter().enumerate().map(|(i, q)| view! {
            <div class="row"><span class="what"><bdi class="name">{q.name.clone()}</bdi><span class="sub">{money(q.amount)}</span></span>
                <button type="button" class="text" aria-label=w::delete_this(&q.name) on:click=move |_| app.quick.update(|l| { l.remove(i); })>{w::DELETE}</button></div>
        }).collect_view()}
        {form(view! { <div class="two">{field(w::NAME, "text", name)}{amount_field(w::USUAL_AMOUNT, amount)}</div>{pick(w::CATEGORY, category, cats)} }.into_any(), w::ADD_BUTTON, None, move || {
            let q = Quick { name: name_of(name)?, amount: amount_of(amount)?, category: category.get_untracked() };
            app.quick.update(|l| l.push(q));
            name.set(String::new());
            amount.set(String::new());
            Ok(())
        })}
    }
}
