//! What the whole app shares: the book, the chosen day, the open page and sheet.
use crate::device;
use crate::sample::{self, Sample};
use crate::words as w;
use leptos::prelude::*;
use money::saved::{Device, Quick, Row, Saved, Settings};
use money::*;
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Today,
    Bills,
    Accounts,
    Account(String),
    Person(String),
    More,
    Reports,
    Months,
    Extras,
    Extra(Extra),
    Settings,
    Search,
    Examples,
}

/// What is off until the user turns it on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    Saving,
    Investing,
    Goals,
    Budgets,
    Forecast,
}
impl Extra {
    pub fn id(self) -> &'static str {
        Extra::ALL.iter().find(|e| e.0 == self).map_or("", |e| e.1)
    }
    pub const ALL: [(Extra, &'static str, (&'static str, &'static str)); 5] = [
        (Extra::Saving, "saving", w::SAVING), (Extra::Investing, "investing", w::INVESTING), (Extra::Goals, "goals", w::GOALS),
        (Extra::Budgets, "budgets", w::BUDGETS), (Extra::Forecast, "end-of-month", w::FORECAST),
    ];
}

impl Page {
    pub fn parse(hash: &str) -> Page {
        let mut p = hash.trim_start_matches(['#', '/']).splitn(2, '/');
        match (p.next().unwrap_or(""), p.next()) {
            ("bills", _) => Page::Bills,
            ("accounts", None) => Page::Accounts,
            ("accounts", Some(id)) => Page::Account(id.into()),
            ("people", Some(id)) => Page::Person(id.into()),
            ("more", None) => Page::More,
            ("more", Some("reports")) => Page::Reports,
            ("more", Some("months")) => Page::Months,
            ("more", Some("extras")) => Page::Extras,
            ("more", Some("settings")) => Page::Settings,
            ("more", Some("search")) => Page::Search,
            ("more", Some("examples")) => Page::Examples,
            ("more", Some(name)) => Extra::ALL.iter().find(|e| e.1 == name).map_or(Page::More, |e| Page::Extra(e.0)),
            _ => Page::Today,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Sheet {
    Entry(Draft),
    Why,
    ChangeAmount(Occurrence),
    Planned(Option<Occurrence>),
    Goal(Option<String>),
    Budget(Option<String>),
    NewAccount(Use),
    EditAccount(String),
    Categories,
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

#[derive(Clone)]
pub struct Toast {
    pub text: String,
    pub undo: Option<Book>,
}

#[derive(Clone, Copy)]
pub struct App {
    /// The example shown in the preview. `None` in the app itself.
    pub sample: RwSignal<Option<Sample>>,
    /// Everything the user typed.
    pub book: RwSignal<Book>,
    /// The same book with the percentages at 0 when Saving or Investing is off. The screens read this one.
    pub view: Memo<Book>,
    pub extras: RwSignal<Vec<Extra>>,
    pub today: RwSignal<Day>,
    /// The day chosen on the rose.
    pub day: RwSignal<Day>,
    pub now: Memo<DayView>,
    pub page: RwSignal<Page>,
    pub sheet: RwSignal<Option<Sheet>>,
    pub toast: RwSignal<Option<Toast>>,
    pub agreed: RwSignal<Option<Day>>,
    pub asked_unusual: RwSignal<bool>,
    /// "Not now" to setting money aside.
    pub not_now: RwSignal<bool>,
    pub knows_rose: RwSignal<bool>,
    pub quick: RwSignal<Vec<Quick>>,
    /// Days before a bill, 0 is off.
    pub reminder: RwSignal<u32>,
    /// Goes up when the size or the colours change, so the roses draw again.
    pub look: RwSignal<u32>,
    pub opened: StoredValue<bool>,
    /// The rows of the file, as last written.
    kept: StoredValue<Vec<Row>>,
    writing: StoredValue<bool>,
    toasts: StoredValue<u32>,
}

impl App {
    /// The preview, with examples. Nothing is kept.
    pub fn preview() -> App {
        let search = window().location().search().unwrap_or_default();
        let s = Sample::named(search.split("sample=").nth(1).unwrap_or("").split('&').next().unwrap_or(""));
        let (book, today) = sample::book(s);
        let mut saved = Saved { book, ..Saved::default() };
        saved.settings.extras = s.extras().iter().map(|e| e.id().to_string()).collect();
        App::new(Some(s), saved, today, vec![])
    }

    /// The app itself, with the rows of its file.
    pub fn from_file(rows: Vec<Row>, saved: Saved) -> App {
        let app = App::new(None, saved, device::today(), rows);
        Effect::new(move |_| {
            app.saved();
            app.write();
        });
        app
    }

    fn new(sample: Option<Sample>, saved: Saved, today: Day, kept: Vec<Row>) -> App {
        let Saved { book, settings, device } = saved;
        let extras: Vec<Extra> = Extra::ALL.iter().filter(|e| settings.extras.iter().any(|x| x == e.1)).map(|e| e.0).collect();
        let (book, today, extras) = (RwSignal::new(book), RwSignal::new(today), RwSignal::new(extras));
        let view = Memo::new(move |_| {
            let (mut b, on) = (book.get(), extras.get());
            for r in &mut b.rates {
                r.save *= on.contains(&Extra::Saving) as i64;
                r.invest *= on.contains(&Extra::Investing) as i64;
            }
            b
        });
        App {
            sample: RwSignal::new(sample), book, view, extras, today,
            day: RwSignal::new(today.get_untracked()),
            now: Memo::new(move |_| view.with(|b| b.day(today.get()))),
            page: RwSignal::new(Page::parse(&window().location().hash().unwrap_or_default())),
            sheet: RwSignal::new(None),
            toast: RwSignal::new(None),
            agreed: RwSignal::new(device.agreed),
            asked_unusual: RwSignal::new(false),
            not_now: RwSignal::new(false),
            knows_rose: RwSignal::new(device.knows_rose),
            quick: RwSignal::new(settings.quick),
            reminder: RwSignal::new(settings.reminder),
            look: RwSignal::new(0),
            opened: StoredValue::new(false),
            kept: StoredValue::new(kept),
            writing: StoredValue::new(false),
            toasts: StoredValue::new(0),
        }
    }

    fn saved(self) -> Saved {
        Saved {
            book: self.book.get(),
            settings: Settings { extras: self.extras.get().iter().map(|e| e.id().to_string()).collect(), reminder: self.reminder.get(), quick: self.quick.get() },
            device: Device { agreed: self.agreed.get(), knows_rose: self.knows_rose.get() },
        }
    }

    /// Writes one state at a time, until the file holds the last one.
    fn write(self) {
        if self.writing.get_value() {
            return;
        }
        self.writing.set_value(true);
        leptos::task::spawn_local(async move {
            loop {
                let (before, after) = (self.kept.get_value(), untrack(|| self.saved()).rows());
                if before == after {
                    break;
                }
                if let Err(e) = device::save(&before, &after).await {
                    self.say(&w::not_saved(&e), None);
                    break;
                }
                self.kept.set_value(after);
            }
            self.writing.set_value(false);
        });
    }

    /// Moves to the new day by itself. Examples stay on their own day.
    pub fn check_day(self) {
        let (old, new) = (self.today.get_untracked(), device::today());
        if old == new || !self.sample.get_untracked().is_none_or(|s| s == Sample::Now) {
            return;
        }
        if self.day.get_untracked() == old {
            self.day.set(new);
        }
        self.today.set(new);
        if old.period(1) != new.period(1) {
            self.asked_unusual.set(false);
        }
        self.not_now.set(false);
    }

    pub fn load(self, s: Sample) {
        let (book, today) = sample::book(s);
        self.sample.set(Some(s));
        self.toast.set(None);
        self.asked_unusual.set(false);
        self.not_now.set(false);
        self.extras.set(s.extras());
        self.today.set(today);
        self.day.set(today);
        self.book.set(book);
        self.go("");
    }

    pub fn has(self, e: Extra) -> bool {
        self.extras.with(|x| x.contains(&e))
    }
    pub fn switch(self, e: Extra) {
        self.extras.update(|x| if x.contains(&e) { x.retain(|y| *y != e) } else { x.push(e) });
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
        let (id, on, o) = (device::new_id(), self.today.get_untracked(), o.clone());
        self.change(if amount.is_some() { w::ADDED } else { w::NOT_ADDED }, |b| {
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
