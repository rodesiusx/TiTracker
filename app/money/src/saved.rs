//! Cuts the book into rows, so only what changed is written. Each row has a kind and an id of its own.
use crate::{Account, Book, Category, Cents, Day, Use};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// A common expense, one touch away.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quick {
    pub name: String,
    pub amount: Cents,
    pub category: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// The ones that are on.
    pub features: Vec<String>,
    /// 0 is the dirham, 1 the euro, 2 the dollar. Only the sign, nothing is converted.
    pub currency: usize,
    pub notifications: bool,
    /// Days before a bill, 0 is off.
    pub reminder: u32,
    pub quick: Vec<Quick>,
}

/// What stays on this device and is never synced.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub agreed: Option<Day>,
    /// "navy" or "green". `None` is purple.
    pub look: Option<String>,
    /// The shapes that are not the usual ones, such as "btn-pill".
    pub shape: Vec<String>,
    /// `None` follows the device.
    pub dark: Option<bool>,
    /// Notifications here say neither the name nor the amount.
    pub hide: bool,
    /// "ar", "fr" or "en". `None` follows the device.
    pub lang: Option<String>,
}

/// Everything the app keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub book: Book,
    pub settings: Settings,
    pub device: Device,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub kind: String,
    pub id: String,
    /// `None` is deleted.
    pub data: Option<Value>,
}

/// The lists of the book, and the fields that make the id of a row.
const LISTS: [(&str, &[&str]); 10] = [
    ("accounts", &["id"]), ("entries", &["id"]), ("rules", &["id"]), ("answers", &["occurrence"]), ("people", &["id"]),
    ("write_offs", &["person", "date"]), ("goals", &["id"]), ("budgets", &["category"]), ("rates", &["from"]), ("categories", &["id"]),
];

impl Default for Saved {
    /// A new user: one account, Cash, and the usual categories.
    fn default() -> Saved {
        let quick = [("Coffee", 20, "food"), ("Lunch", 50, "food"), ("Taxi", 15, "transport"), ("Groceries", 100, "food")];
        let categories = ["Food", "Transport", "Shopping", "Bills", "Health", "Fun", "Education", "Travel", "Gifts", "Salary", "Other"];
        Saved {
            book: Book {
                start_day: 1,
                accounts: vec![Account { id: "cash".into(), name: "Cash".into(), usage: Use::Spend, opening: 0, archived: false }],
                entries: vec![], rules: vec![], answers: vec![], people: vec![], write_offs: vec![], goals: vec![], budgets: vec![], rates: vec![],
                categories: categories.map(|n| Category { id: n.to_lowercase(), name: n.into(), income: n == "Salary", archived: false }).into(),
            },
            settings: Settings { features: vec!["bills".into(), "debts".into()], currency: 0, notifications: true, reminder: 1, quick: quick.map(|(n, a, c)| Quick { name: n.into(), amount: a * 100, category: c.into() }).into() },
            device: Device::default(),
        }
    }
}

fn object<T: Serialize>(x: &T) -> Map<String, Value> {
    match serde_json::to_value(x) {
        Ok(Value::Object(m)) => m,
        _ => unreachable!("these are plain structs"),
    }
}

impl Saved {
    pub fn rows(&self) -> Vec<Row> {
        let mut book = object(&self.book);
        let mut out = vec![];
        for (kind, keys) in LISTS {
            if let Some(Value::Array(list)) = book.remove(kind) {
                out.extend(list.into_iter().map(|data| {
                    let id = keys.iter().map(|k| data[k].as_str().unwrap_or_default()).collect::<Vec<_>>().join(":");
                    Row { kind: kind.into(), id, data: Some(data) }
                }));
            }
        }
        // What is left of the book is its settings.
        for (kind, fields) in [("setting", book), ("setting", object(&self.settings)), ("device", object(&self.device))] {
            out.extend(fields.into_iter().filter(|f| !f.1.is_null()).map(|(id, data)| Row { kind: kind.into(), id, data: Some(data) }));
        }
        out
    }

    /// Rows in the order they were made. What is missing takes its first value.
    pub fn from_rows(rows: Vec<Row>) -> Result<Saved, String> {
        let first = Saved::default();
        if rows.is_empty() {
            return Ok(first);
        }
        let (mut book, mut settings, mut device) = (object(&first.book), object(&first.settings), object(&first.device));
        let mut lists: HashMap<String, Vec<Value>> = HashMap::new();
        for r in rows {
            let Some(data) = r.data else { continue };
            match r.kind.as_str() {
                // Its old name, when bills and debts were always on.
                "setting" if r.id == "extras" => if let (Value::Array(old), Some(Value::Array(new))) = (data, settings.get_mut("features")) { new.extend(old) },
                "setting" if book.contains_key(&r.id) => drop(book.insert(r.id, data)),
                "setting" => drop(settings.insert(r.id, data)),
                "device" => drop(device.insert(r.id, data)),
                _ => lists.entry(r.kind).or_default().push(data),
            }
        }
        for (kind, _) in LISTS {
            book.insert(kind.into(), Value::Array(lists.remove(kind).unwrap_or_default()));
        }
        fn read<T: DeserializeOwned>(m: Map<String, Value>) -> Result<T, String> {
            serde_json::from_value(Value::Object(m)).map_err(|e| e.to_string())
        }
        let mut book: Book = read(book)?;
        book.rates.sort_by_key(|r| r.from);
        Ok(Saved { book, settings: read(settings)?, device: read(device)? })
    }
}

/// What to write to go from one state to the next.
pub fn changes(before: &[Row], after: &[Row]) -> Vec<Row> {
    let old: HashMap<_, _> = before.iter().map(|r| ((&r.kind, &r.id), &r.data)).collect();
    let new: HashMap<_, _> = after.iter().map(|r| ((&r.kind, &r.id), ())).collect();
    let gone = before.iter().filter(|r| !new.contains_key(&(&r.kind, &r.id))).map(|r| Row { data: None, ..r.clone() });
    after.iter().filter(|r| old.get(&(&r.kind, &r.id)) != Some(&&r.data)).cloned().chain(gone).collect()
}
