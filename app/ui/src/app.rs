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
    Home,
    All,
    Accounts,
    Account(String),
    Person(String),
    More,
    Feature(Feature),
    Settings { features: bool },
    Appearance,
    Examples,
}

/// What the user turns on or off. Off, it is nowhere in the app.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feature {
    Bills,
    Debts,
    Saving,
    Investing,
    Goals,
    Budgets,
    Forecast,
    Reports,
}
impl Feature {
    pub const ALL: [(Feature, &'static str); 8] = [
        (Feature::Bills, "bills"), (Feature::Debts, "debts"), (Feature::Saving, "saving"), (Feature::Investing, "investing"),
        (Feature::Goals, "goals"), (Feature::Budgets, "budgets"), (Feature::Forecast, "end-of-month"), (Feature::Reports, "reports"),
    ];
    pub fn id(self) -> &'static str {
        Feature::ALL.iter().find(|f| f.0 == self).map_or("", |f| f.1)
    }
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Feature::Bills => (w::bills(), w::bills_sub()),
            Feature::Debts => (w::debts(), w::debts_sub()),
            Feature::Saving => (w::saving(), w::saving_sub()),
            Feature::Investing => (w::investing(), w::investing_sub()),
            Feature::Goals => (w::goals(), w::goals_sub()),
            Feature::Budgets => (w::budgets(), w::budgets_sub()),
            Feature::Forecast => (w::forecast(), w::forecast_sub()),
            Feature::Reports => (w::reports(), w::reports_sub()),
        }
    }
}

impl Page {
    pub fn parse(hash: &str) -> Page {
        let mut p = hash.trim_start_matches(['#', '/']).splitn(2, '/');
        match (p.next().unwrap_or(""), p.next()) {
            ("all", _) => Page::All,
            ("accounts", None) => Page::Accounts,
            ("accounts", Some(id)) => Page::Account(id.into()),
            ("people", Some(id)) => Page::Person(id.into()),
            ("more", _) => Page::More,
            ("settings", Some("appearance")) => Page::Appearance,
            ("settings", part) => Page::Settings { features: part == Some("features") },
            ("examples", _) => Page::Examples,
            (name, _) => Feature::ALL.iter().find(|f| f.1 == name).map_or(Page::Home, |f| Page::Feature(f.0)),
        }
    }
}

/// The shapes the user chooses, each a class of the whole app. The first of each is the usual one.
pub const SHAPES: [&[&str]; 7] = [
    &["btn-round", "btn-square", "btn-pill"], &["box-round", "box-small", "box-square"], &["list-lines", "list-cards"],
    &["row-wide", "row-tight"], &["menu-bar", "menu-float"], &["pie-full", "pie-ring"], &["top-waves", "top-line"],
];
pub type Shape = [&'static str; SHAPES.len()];
fn shape_of(names: &[String]) -> Shape {
    SHAPES.map(|all| *all.iter().find(|x| names.iter().any(|n| n == *x)).unwrap_or(&all[0]))
}

/// The theme. Only colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Purple,
    Navy,
    Green,
}
impl Look {
    pub const ALL: [(Look, &'static str, &'static str); 3] = [(Look::Purple, "purple", "d1"), (Look::Navy, "navy", "d2"), (Look::Green, "green", "d3")];
    fn named(name: &str) -> Look {
        Look::ALL.iter().find(|l| l.1 == name).map_or(Look::Purple, |l| l.0)
    }
    fn of(self) -> (&'static str, &'static str) {
        Look::ALL.iter().find(|l| l.0 == self).map_or(("", ""), |l| (l.1, l.2))
    }
}

/// The side menu shows from `wide`, with words from `words`. `short` leaves out a line here and there.
#[derive(Clone, Copy, PartialEq)]
pub struct Size {
    pub wide: bool,
    words: bool,
    pub short: bool,
}
impl Size {
    fn now() -> Size {
        let n = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        let (x, y) = (n(window().inner_width()), n(window().inner_height()));
        Size { wide: x >= 1100.0, words: x >= 1240.0, short: y < 830.0 }
    }
}

fn device_is_dark() -> bool {
    window().match_media("(prefers-color-scheme: dark)").ok().flatten().is_some_and(|m| m.matches())
}
fn device_lang() -> usize {
    let lang = window().navigator().language().unwrap_or_default();
    w::LANGS.iter().position(|l| lang.starts_with(l.0)).unwrap_or(2)
}

#[derive(Clone, PartialEq)]
pub enum Sheet {
    Entry(Draft),
    Why,
    ChangeAmount(Occurrence),
    Planned(Option<Occurrence>),
    /// The question about one item, from its notification.
    Ask(Occurrence),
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
    /// The same book as the screens show it: the percentages at 0 when Saving or Investing is off,
    /// and the names the app gave in the language of the user.
    pub view: Memo<Book>,
    pub features: RwSignal<Vec<Feature>>,
    pub today: RwSignal<Day>,
    /// The day chosen in the week of the first screen.
    pub day: RwSignal<Day>,
    pub now: Memo<DayView>,
    pub page: RwSignal<Page>,
    pub sheet: RwSignal<Option<Sheet>>,
    pub toast: RwSignal<Option<Toast>>,
    pub agreed: RwSignal<Option<Day>>,
    pub asked_unusual: RwSignal<bool>,
    /// "Not now" to setting money aside.
    pub not_now: RwSignal<bool>,
    pub quick: RwSignal<Vec<Quick>>,
    /// Days before a bill, 0 is off.
    pub reminder: RwSignal<u32>,
    pub notifications: RwSignal<bool>,
    pub hide: RwSignal<bool>,
    /// The phone lets the app send notifications.
    pub allowed: RwSignal<bool>,
    /// Typed in the search box.
    pub search: RwSignal<String>,
    /// The language and the currency, as places in their lists. Everything is drawn again when they change.
    pub words: RwSignal<(usize, usize)>,
    /// The language the user chose. `None` follows the device.
    lang: RwSignal<Option<String>>,
    pub look: RwSignal<Look>,
    pub shape: RwSignal<Shape>,
    /// `None` follows the device.
    pub dark: RwSignal<Option<bool>>,
    device_dark: RwSignal<bool>,
    pub size: RwSignal<Size>,
    /// The rows of the file, as last written.
    kept: StoredValue<Vec<Row>>,
    writing: StoredValue<bool>,
    toasts: StoredValue<u32>,
}

impl App {
    /// The preview, with examples. Nothing is kept.
    pub fn preview() -> App {
        let query = window().location().search().unwrap_or_default();
        let find = |name: &str| query.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix(name)?.strip_prefix('=')).map(String::from);
        let s = Sample::named(&find("sample").unwrap_or_default());
        let (book, today) = sample::book(s);
        let mut saved = Saved { book, ..Saved::default() };
        saved.settings.features = s.features().iter().map(|e| e.id().to_string()).collect();
        saved.device.look = find("look");
        saved.device.shape = find("shape").unwrap_or_default().split(',').map(String::from).collect();
        saved.device.lang = find("lang");
        saved.device.dark = find("dark").map(|d| d == "1");
        App::new(Some(s), saved, today, vec![])
    }

    /// The app itself, with the rows of its file.
    pub fn from_file(rows: Vec<Row>, saved: Saved) -> App {
        let app = App::new(None, saved, device::today(), rows);
        Effect::new(move |_| {
            app.saved();
            app.write();
        });
        let plan = Memo::new(move |_| app.plan());
        Effect::new(move |_| device::plan(plan.get()));
        app.came_back();
        app
    }

    fn new(sample: Option<Sample>, saved: Saved, today: Day, kept: Vec<Row>) -> App {
        let Saved { book, settings, device } = saved;
        let features: Vec<Feature> = Feature::ALL.iter().filter(|f| settings.features.iter().any(|x| x == f.1)).map(|f| f.0).collect();
        let lang = device.lang.as_ref().and_then(|l| w::LANGS.iter().position(|x| x.0 == l)).unwrap_or_else(device_lang);
        w::set(lang, settings.currency);
        let (sample, words) = (RwSignal::new(sample), RwSignal::new((lang, settings.currency.min(2))));
        let (book, today, features) = (RwSignal::new(book), RwSignal::new(today), RwSignal::new(features));
        let view = Memo::new(move |_| {
            words.track();
            let (mut b, on) = (book.get(), features.get());
            for r in &mut b.rates {
                r.save *= on.contains(&Feature::Saving) as i64;
                r.invest *= on.contains(&Feature::Investing) as i64;
            }
            // What is off counts as 0. The book itself keeps everything.
            if !on.contains(&Feature::Bills) {
                b.rules.clear();
            }
            if !on.contains(&Feature::Debts) {
                b.people.iter_mut().for_each(|p| p.due = None);
            }
            let all = sample.with(Option::is_some);
            let rename = |mine: bool, name: &mut String| if let Some(n) = w::known(name).filter(|_| mine) { *name = n.into() };
            b.categories.iter_mut().for_each(|c| rename(c.id == c.name.to_lowercase(), &mut c.name));
            b.accounts.iter_mut().for_each(|a| rename(all || a.id == "cash", &mut a.name));
            if all {
                b.entries.iter_mut().for_each(|e| rename(true, &mut e.name));
                b.rules.iter_mut().for_each(|r| rename(true, &mut r.name));
                b.goals.iter_mut().for_each(|g| rename(true, &mut g.name));
            }
            b
        });
        App {
            sample, book, view, features, today, words,
            day: RwSignal::new(today.get_untracked()),
            now: Memo::new(move |_| view.with(|b| b.day(today.get()))),
            page: RwSignal::new(Page::parse(&window().location().hash().unwrap_or_default())),
            sheet: RwSignal::new(None),
            toast: RwSignal::new(None),
            agreed: RwSignal::new(device.agreed),
            asked_unusual: RwSignal::new(false),
            not_now: RwSignal::new(false),
            quick: RwSignal::new(settings.quick),
            reminder: RwSignal::new(settings.reminder),
            notifications: RwSignal::new(settings.notifications),
            hide: RwSignal::new(device.hide),
            allowed: RwSignal::new(device::allowed()),
            search: RwSignal::new(String::new()),
            lang: RwSignal::new(device.lang),
            look: RwSignal::new(Look::named(device.look.as_deref().unwrap_or_default())),
            shape: RwSignal::new(shape_of(&device.shape)),
            dark: RwSignal::new(device.dark),
            device_dark: RwSignal::new(device_is_dark()),
            size: RwSignal::new(Size::now()),
            kept: StoredValue::new(kept),
            writing: StoredValue::new(false),
            toasts: StoredValue::new(0),
        }
    }

    fn saved(self) -> Saved {
        let look = self.look.get();
        Saved {
            book: self.book.get(),
            settings: Settings {
                features: self.features.get().iter().map(|f| f.id().to_string()).collect(),
                currency: self.words.get().1, notifications: self.notifications.get(), reminder: self.reminder.get(), quick: self.quick.get(),
            },
            device: Device {
                agreed: self.agreed.get(), look: (look != Look::Purple).then(|| look.of().0.into()),
                shape: self.shape.get().iter().zip(SHAPES).filter(|(s, all)| **s != all[0]).map(|(s, _)| s.to_string()).collect(),
                dark: self.dark.get(), hide: self.hide.get(), lang: self.lang.get(),
            },
        }
    }

    pub fn is_dark(self) -> bool {
        self.dark.get().unwrap_or(self.device_dark.get())
    }
    pub fn wide(self) -> bool {
        self.size.get().wide
    }
    pub fn shaped(self, name: &str) -> bool {
        self.shape.with(|s| s.contains(&name))
    }
    /// The classes of the whole app: its theme, its shapes and its size.
    pub fn class(self) -> String {
        let s = self.size.get();
        let on = |yes: bool, name: &'static str| if yes { name } else { "" };
        format!("app {} {} {}{}{}{}", self.look.get().of().1, self.shape.get().join(" "), if s.wide { "c" } else { "p" }, on(self.is_dark(), " dark"), on(s.wide && !s.words, " slim"), on(s.short, " short"))
    }
    /// The window or the colours of the device changed.
    pub fn measure(self) {
        let s = Size::now();
        if self.size.get_untracked() != s {
            self.size.set(s);
        }
        if self.device_dark.get_untracked() != device_is_dark() {
            self.device_dark.set(device_is_dark());
        }
    }
    pub fn set_lang(self, i: usize) {
        self.lang.set(Some(w::LANGS[i].0.into()));
        self.set_words(i, self.words.get_untracked().1);
    }
    pub fn set_currency(self, i: usize) {
        self.set_words(self.words.get_untracked().0, i);
    }
    fn set_words(self, lang: usize, currency: usize) {
        w::set(lang, currency);
        self.toast.set(None);
        self.words.set((lang, currency));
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

    /// Moves to the new day by itself. Examples stay on their own day. Not while nobody looks:
    /// a new plan takes away the notifications that show.
    pub fn check_day(self) {
        let (old, new) = (self.today.get_untracked(), device::today());
        if old == new || document().hidden() || !self.sample.get_untracked().is_none_or(|s| s == Sample::Now) {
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
        self.features.set(s.features());
        self.today.set(today);
        self.day.set(today);
        self.book.set(book);
        self.go("");
    }

    /// What the device says in the next year, also while the app is closed.
    fn plan(self) -> device::Plan {
        self.words.track();
        let (today, hide) = (self.today.get(), self.hide.get());
        let list = if self.has(Feature::Bills) && self.notifications.get() {
            self.view.with(|b| b.notices(today, today.add(370), self.reminder.get()))
        } else {
            vec![]
        };
        device::Plan::new(w::bills(), list.into_iter().take(150).map(|n| device::Notice::new(&n, w::notice(&n, hide))).collect())
    }
    /// The app shows again, maybe from a touch on a notification.
    pub fn came_back(self) {
        self.check_day();
        if self.allowed.get_untracked() != device::allowed() {
            self.allowed.set(device::allowed());
        }
        leptos::task::spawn_local(async move {
            let Some(id) = device::opened().await else { return };
            if self.sheet.with_untracked(Option::is_none) {
                self.go("bills");
            }
            let item = self.view.with_untracked(|b| b.occurrences(self.today.get_untracked().add(370)).into_iter().find(|o| o.id == id && o.settled_on.is_none()));
            // The step to the page closes sheets, so this one comes after it.
            set_timeout(move || if let Some(o) = item { self.open(Sheet::Ask(o)) }, std::time::Duration::from_millis(200));
        });
    }
    /// The phone must still be asked, and there is something to say.
    pub fn must_ask(self) -> bool {
        self.has(Feature::Bills) && self.notifications.get() && !self.allowed.get() && self.view.with(|b| !b.rules.is_empty())
    }

    pub fn has(self, f: Feature) -> bool {
        self.features.with(|x| x.contains(&f))
    }
    /// Savings and investments are nowhere when what uses them is off.
    pub fn uses(self, usage: Use) -> bool {
        match usage {
            Use::Spend => true,
            Use::Save => self.has(Feature::Saving) || self.has(Feature::Goals),
            Use::Invest => self.has(Feature::Investing),
        }
    }
    pub fn switch(self, f: Feature) {
        self.features.update(|x| if x.contains(&f) { x.retain(|y| *y != f) } else { x.push(f) });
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

    /// Answers a planned item. Adding uses the due date, or today when it is paid before.
    pub fn answer(self, o: &Occurrence, amount: Option<Cents>) {
        let (on, id, o) = (self.today.get_untracked(), device::new_id(), o.clone());
        self.change(if amount.is_some() { w::added() } else { w::not_added() }, |b| settle(b, o, amount, id, on));
    }
    pub fn pay_all(self, all: &[Occurrence]) {
        let on = self.today.get_untracked();
        let all: Vec<_> = all.iter().map(|o| (o.clone(), device::new_id())).collect();
        self.change(w::added(), |b| all.into_iter().for_each(|(o, id)| { let amount = o.amount; settle(b, o, Some(amount), id, on) }));
    }
}

fn settle(b: &mut Book, o: Occurrence, amount: Option<Cents>, id: String, on: Day) {
    if let Some(amount) = amount {
        let kind = if o.income { Kind::Income } else { Kind::Expense };
        b.entries.push(Entry { id, category: o.category.clone(), planned: Some(o.id.clone()), counts: o.counts, ..Entry::new(kind, amount, o.due.min(on), &o.account, &o.name) });
    }
    b.answers.push(Answer { occurrence: o.id, on, added: amount.is_some() });
}

pub fn app() -> App {
    expect_context()
}

pub fn is_typing(ev: &web_sys::KeyboardEvent) -> bool {
    ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|e| matches!(e.tag_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA"))
}
