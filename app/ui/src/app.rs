//! What the whole app shares: the book, the chosen day, the open page and sheet.
use crate::sample::{self, Sample};
use leptos::prelude::*;
use money::*;
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Month,
    Plan,
    Accounts,
    Account(String),
    Person(String),
    Stats,
    StatsMonth(Day),
    Me,
}

impl Page {
    pub fn parse(hash: &str) -> Page {
        let mut p = hash.trim_start_matches(['#', '/']).splitn(2, '/');
        match (p.next().unwrap_or(""), p.next()) {
            ("plan", _) => Page::Plan,
            ("accounts", None) => Page::Accounts,
            ("accounts", Some(id)) => Page::Account(id.into()),
            ("people", Some(id)) => Page::Person(id.into()),
            ("stats", None) => Page::Stats,
            ("stats", Some(day)) => Day::parse(day).map_or(Page::Stats, Page::StatsMonth),
            ("me", _) => Page::Me,
            _ => Page::Month,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Sheet {
    Entry(Draft),
    Why,
    ChangeAmount(Occurrence),
    Planned(Option<Occurrence>),
    Rates,
    Goal(Option<String>),
    Budget(Option<String>),
    NewAccount,
    /// Count the cash, or type today's value.
    Count(String),
    Quick,
    Agreement,
}

/// A new entry with some answers already filled in, or an entry to change.
#[derive(Clone, Default, PartialEq)]
pub struct Draft {
    pub edit: Option<String>,
    pub kind: Option<Kind>,
    pub amount: Option<Cents>,
    pub account: Option<String>,
    pub to: Option<String>,
    pub person: Option<String>,
    pub date: Option<Day>,
}

#[derive(Clone, PartialEq)]
pub struct Quick {
    pub name: String,
    pub amount: Cents,
    pub category: String,
}

#[derive(Clone)]
pub struct Toast {
    pub text: String,
    pub undo: Option<Book>,
}

#[derive(Clone, Copy)]
pub struct App {
    pub sample: RwSignal<Sample>,
    pub book: RwSignal<Book>,
    pub today: RwSignal<Day>,
    /// The day chosen on the rose.
    pub day: RwSignal<Day>,
    pub now: Memo<DayView>,
    pub page: RwSignal<Page>,
    pub sheet: RwSignal<Option<Sheet>>,
    pub toast: RwSignal<Option<Toast>>,
    pub agreed: RwSignal<Option<Day>>,
    pub asked_unusual: RwSignal<bool>,
    pub quick: RwSignal<Vec<Quick>>,
    /// Days before a bill, 0 is off.
    pub reminder: RwSignal<u32>,
    /// Goes up when the size or the colours change, so the roses draw again.
    pub look: RwSignal<u32>,
    pub opened: StoredValue<bool>,
    ids: StoredValue<u32>,
    toasts: StoredValue<u32>,
}

const AGREED: &str = "ttracker.agreement.1";

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

impl App {
    pub fn new() -> App {
        let search = window().location().search().unwrap_or_default();
        let s = Sample::named(search.split("sample=").nth(1).unwrap_or("").split('&').next().unwrap_or(""));
        let (book, today) = sample::book(s);
        let (book, today) = (RwSignal::new(book), RwSignal::new(today));
        let quick = [("Coffee", 20, "food"), ("Lunch", 50, "food"), ("Transport", 15, "transport"), ("Groceries", 100, "food")]
            .map(|(n, a, c)| Quick { name: n.into(), amount: a * 100, category: c.into() });
        App {
            sample: RwSignal::new(s), book, today,
            day: RwSignal::new(today.get_untracked()),
            now: Memo::new(move |_| book.with(|b| b.day(today.get()))),
            page: RwSignal::new(Page::parse(&window().location().hash().unwrap_or_default())),
            sheet: RwSignal::new(None),
            toast: RwSignal::new(None),
            agreed: RwSignal::new(storage().and_then(|s| s.get_item(AGREED).ok().flatten()).and_then(|d| Day::parse(&d))),
            asked_unusual: RwSignal::new(false),
            quick: RwSignal::new(quick.into()),
            reminder: RwSignal::new(1),
            look: RwSignal::new(0),
            opened: StoredValue::new(false),
            ids: StoredValue::new(0),
            toasts: StoredValue::new(0),
        }
    }

    pub fn load(self, s: Sample) {
        let (book, today) = sample::book(s);
        self.sample.set(s);
        self.toast.set(None);
        self.asked_unusual.set(false);
        self.today.set(today);
        self.day.set(today);
        self.book.set(book);
        self.go("");
    }

    pub fn agree(self) {
        let today = js_sys::Date::new_0();
        let day = Day::new(today.get_full_year() as i32, today.get_month() + 1, today.get_date());
        if let Some(s) = storage() {
            let _ = s.set_item(AGREED, &day.to_string());
        }
        self.agreed.set(Some(day));
    }

    pub fn new_id(self) -> String {
        self.ids.update_value(|n| *n += 1);
        format!("n{}", self.ids.get_value())
    }

    pub fn go(self, path: &str) {
        let _ = window().location().set_hash(&format!("/{path}"));
    }

    /// Opens a sheet. It gets its own step in the history, so Back closes it.
    pub fn open(self, s: Sheet) {
        if self.sheet.with_untracked(Option::is_none) && let Ok(h) = window().history() {
            let _ = h.push_state(&JsValue::TRUE, "");
        }
        self.sheet.set(Some(s));
    }
    pub fn close(self) {
        if self.sheet.with_untracked(Option::is_some) {
            self.sheet.set(None);
            if let Ok(h) = window().history() {
                let _ = h.back();
            }
        }
    }

    /// Changes the book and offers to undo it.
    pub fn change(self, text: &str, f: impl FnOnce(&mut Book)) {
        let before = self.book.get_untracked();
        self.book.update(f);
        self.say(text, Some(before));
    }
    pub fn say(self, text: &str, undo: Option<Book>) {
        self.toast.set(Some(Toast { text: text.into(), undo }));
        self.toasts.update_value(|n| *n += 1);
        let mine = self.toasts.get_value();
        set_timeout(move || if self.toasts.get_value() == mine { self.toast.set(None) }, std::time::Duration::from_secs(6));
    }

    /// Answers a planned item. Adding uses the due date, not today.
    pub fn answer(self, o: &Occurrence, amount: Option<Cents>) {
        let (id, on, o) = (self.new_id(), self.today.get_untracked(), o.clone());
        self.change(if amount.is_some() { "Added" } else { "Not added" }, |b| {
            if let Some(amount) = amount {
                let kind = if o.income { Kind::Income } else { Kind::Expense };
                b.entries.push(Entry {
                    id, category: o.category.clone(), planned: Some(o.id.clone()), counts: o.counts,
                    ..Entry::new(kind, amount, o.due, &o.account, &o.name)
                });
            }
            b.answers.push(Answer { occurrence: o.id, on, added: amount.is_some() });
        });
    }

    pub fn step_day(self, by: i32) {
        let (today, now) = (self.today.get_untracked(), self.now.get_untracked());
        let d = self.day.get_untracked().add(by);
        self.day.set(d.clamp(now.period.from, today));
    }
}

pub fn app() -> App {
    expect_context()
}

pub fn reduced_motion() -> bool {
    window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches())
}

pub fn is_typing(ev: &web_sys::KeyboardEvent) -> bool {
    ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|e| matches!(e.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA"))
}
