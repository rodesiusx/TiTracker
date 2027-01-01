//! Finds entries over all dates.
use crate::{Book, Cents, Day, Entry, Kind, money};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Group {
    Expense,
    Income,
    Move,
    Debt,
    Correction,
}

impl Kind {
    pub fn group(self) -> Group {
        match self {
            Kind::Expense => Group::Expense,
            Kind::Income => Group::Income,
            Kind::Move => Group::Move,
            k if k.is_debt() => Group::Debt,
            _ => Group::Correction,
        }
    }
}

/// What is empty accepts everything.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub text: String,
    pub group: Option<Group>,
    pub account: Option<String>,
    pub category: Option<String>,
    pub from: Option<Day>,
    pub to: Option<Day>,
}

/// The same letters for the same word: no capitals, no vowel marks, one alef, one set of digits.
pub fn simple(s: &str) -> String {
    s.to_lowercase().chars().filter_map(|c| match c {
        '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{200E}' | '\u{200F}' | '\u{2066}'..='\u{2069}' => None,
        'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
        'ى' => Some('ي'),
        'ة' => Some('ه'),
        '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10),
        'à' | 'â' => Some('a'),
        'é' | 'è' | 'ê' | 'ë' => Some('e'),
        'î' | 'ï' => Some('i'),
        'ô' => Some('o'),
        'ù' | 'û' => Some('u'),
        'ç' => Some('c'),
        c => Some(c),
    }).collect()
}

impl Book {
    /// Newest first. Every word typed must be somewhere in the entry.
    pub fn find(&self, f: &Filter) -> Vec<&Entry> {
        let words: Vec<_> = simple(&f.text).split_whitespace().map(String::from).collect();
        let mut out: Vec<_> = self.entries.iter().rev().filter(|e| {
            f.group.is_none_or(|g| e.kind.group() == g)
                && f.account.as_ref().is_none_or(|a| *a == e.account || Some(a) == e.to.as_ref())
                && f.category.as_ref().is_none_or(|c| Some(c) == e.category.as_ref())
                && f.from.is_none_or(|d| d <= e.date)
                && f.to.is_none_or(|d| e.date <= d)
                && (words.is_empty() || {
                    let person = e.person.as_ref().and_then(|p| self.people.iter().find(|x| x.id == *p)).map_or("", |p| &p.name);
                    let category = e.category.as_ref().and_then(|c| self.categories.iter().find(|x| x.id == *c)).map_or("", |c| &c.name);
                    let amount = money(e.amount);
                    let all = simple(&[&e.name, &e.note, person, category, &amount, &amount.replace(',', "")].join("\n"));
                    words.iter().all(|w| all.contains(w.as_str()))
                })
        }).collect();
        out.sort_by_key(|e| std::cmp::Reverse(e.date));
        out
    }

    /// Why an account cannot be hidden yet, if it cannot.
    pub fn in_use(&self, id: &str, today: Day) -> Option<InUse> {
        let last = self.entries.iter().map(|e| e.date).max().unwrap_or(today).max(today);
        if self.balance(id, last) != 0 {
            return Some(InUse::Money(self.balance(id, last)));
        }
        let waits = self.rules.iter().any(|r| r.account == id && r.end.is_none_or(|e| e >= today))
            && self.occurrences(today.add(366)).iter().any(|o| o.account == id && o.settled_on.is_none());
        if waits || self.goals.iter().any(|g| g.account == id) {
            return Some(InUse::Plans);
        }
        let others = self.accounts.iter().any(|a| a.id != id && a.usage == crate::Use::Spend && !a.archived);
        (!others).then_some(InUse::Last)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InUse {
    Money(Cents),
    /// A bill or a goal is in it.
    Plans,
    /// The only account to spend from.
    Last,
}
