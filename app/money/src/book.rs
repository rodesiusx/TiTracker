//! What the user typed. Nothing here is calculated.
use crate::Day;
use serde::{Deserialize, Serialize};

/// Whole centimes.
pub type Cents = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Use {
    Spend,
    Save,
    Invest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(rename = "use")]
    pub usage: Use,
    pub opening: Cents,
    /// Hidden from the lists. Its entries stay.
    #[serde(default)]
    pub archived: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Expense,
    Income,
    Move,
    /// Money in, I must pay it back (Credit).
    Borrowed,
    /// Money out, they must pay me back (Debit).
    Lent,
    /// I paid back.
    PaidBack,
    /// They paid me back.
    GotBack,
    /// Correction after counting the cash.
    FixUp,
    FixDown,
    /// New value typed for an invest account.
    ValueUp,
    ValueDown,
}

impl Kind {
    pub fn comes_in(self) -> bool {
        matches!(self, Kind::Income | Kind::Borrowed | Kind::GotBack | Kind::FixUp | Kind::ValueUp)
    }
    pub fn is_debt(self) -> bool {
        matches!(self, Kind::Borrowed | Kind::Lent | Kind::PaidBack | Kind::GotBack)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub amount: Cents,
    pub date: Day,
    /// The account it touches. For a move, the account it leaves.
    pub account: String,
    /// Only for a move.
    pub to: Option<String>,
    pub category: Option<String>,
    pub name: String,
    pub note: String,
    pub person: Option<String>,
    pub goal: Option<String>,
    /// The planned item this entry answers.
    pub planned: Option<String>,
    /// Income only: counts for saving.
    pub counts: bool,
}

impl Entry {
    pub fn new(kind: Kind, amount: Cents, date: Day, account: &str, name: &str) -> Entry {
        Entry {
            id: String::new(), kind, amount, date, account: account.into(), to: None, category: None, name: name.into(),
            note: String::new(), person: None, goal: None, planned: None, counts: kind == Kind::Income,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Unit {
    Day,
    Week,
    Month,
    Year,
}

/// A planned expense or income, one time or repeating.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    /// Income when true, expense when false.
    pub income: bool,
    pub name: String,
    pub amount: Cents,
    pub account: String,
    pub category: Option<String>,
    /// `None` is one time.
    pub unit: Option<Unit>,
    pub every: u32,
    pub start: Day,
    pub end: Option<Day>,
    pub counts: bool,
    pub made_on: Day,
    /// Days before, 0 is off. `None` follows the settings.
    pub reminder: Option<u32>,
}
impl Rule {
    /// How many days before its day it reminds. An item of one time does it only when asked.
    pub fn days_before(&self, usual: u32) -> u32 {
        self.reminder.unwrap_or(if self.unit.is_some() { usual } else { 0 })
    }
}

/// The user answered a planned item: added, or not this time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub occurrence: String,
    pub on: Day,
    pub added: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub due: Option<Day>,
}

/// "They will not pay it back". Closes a balance, moves no account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WriteOff {
    pub person: String,
    pub date: Day,
    pub amount: Cents,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub target: Cents,
    pub date: Option<Day>,
    pub account: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Budget {
    pub category: String,
    pub amount: Cents,
}

/// Percentages for income received from this day on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rate {
    pub from: Day,
    pub save: i64,
    pub invest: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub income: bool,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Book {
    /// The month starts on this day, 1 to 28.
    pub start_day: u32,
    pub accounts: Vec<Account>,
    pub entries: Vec<Entry>,
    pub rules: Vec<Rule>,
    pub answers: Vec<Answer>,
    pub people: Vec<Person>,
    pub write_offs: Vec<WriteOff>,
    pub goals: Vec<Goal>,
    pub budgets: Vec<Budget>,
    /// In date order.
    pub rates: Vec<Rate>,
    pub categories: Vec<Category>,
}
