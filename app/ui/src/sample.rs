//! Sample books for the preview. The January ones use the worked examples of the brief.
use crate::app::Feature;
use money::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Sample {
    /// The real day, and a user who started today.
    Now,
    Simple,
    Question,
    Short,
    Empty,
    First,
    January,
    Year,
}

impl Sample {
    pub const ALL: [(Sample, &'static str, &'static str); 8] = [
        (Sample::Now, "now", "Your first day, today"),
        (Sample::Simple, "simple", "Example: 20 January, a full month"),
        (Sample::Question, "question", "Example: a bill asks"),
        (Sample::Short, "short", "Example: not enough money"),
        (Sample::Empty, "empty", "Example: nothing added yet"),
        (Sample::First, "first", "Example: saving is on, income day"),
        (Sample::January, "january", "Example: every feature is on"),
        (Sample::Year, "year", "Example: a full year"),
    ];
    pub fn named(name: &str) -> Sample {
        Sample::ALL.iter().find(|s| s.1 == name).map_or(Sample::Now, |s| s.0)
    }
    pub fn features(self) -> Vec<Feature> {
        match self {
            Sample::First => vec![Feature::Bills, Feature::Debts, Feature::Saving],
            Sample::January | Sample::Year => Feature::ALL.map(|f| f.0).into(),
            _ => vec![Feature::Bills, Feature::Debts],
        }
    }
}

fn jan(n: u32) -> Day {
    Day::new(2027, 1, n)
}

fn account(id: &str, name: &str, usage: Use, opening: Cents) -> Account {
    Account { id: id.into(), name: name.into(), usage, opening: opening * 100, archived: false }
}
fn bill(id: &str, name: &str, amount: Cents, category: &str, start: Day) -> Rule {
    Rule {
        id: id.into(), income: false, name: name.into(), amount: amount * 100, account: "bank".into(), category: Some(category.into()),
        unit: Some(Unit::Month), every: 1, start, end: None, counts: false, made_on: start.period(1).from, reminder: None,
    }
}
fn expense(amount: Cents, date: Day, account: &str, name: &str, category: &str) -> Entry {
    Entry { category: Some(category.into()), ..Entry::new(Kind::Expense, amount * 100, date, account, name) }
}
fn salary(amount: Cents, date: Day) -> Entry {
    Entry { category: Some("salary".into()), ..Entry::new(Kind::Income, amount * 100, date, "bank", "Salary") }
}
fn aside(amount: Cents, date: Day, to: &str, goal: Option<&str>) -> Entry {
    Entry { to: Some(to.into()), goal: goal.map(Into::into), ..Entry::new(Kind::Move, amount * 100, date, "bank", "") }
}
fn debt(kind: Kind, amount: Cents, date: Day, account: &str, who: &str) -> Entry {
    Entry { person: Some(who.into()), ..Entry::new(kind, amount * 100, date, account, "") }
}
/// Adds the entry that answers a planned item, and the answer.
fn answer(b: &mut Book, rule: &str, due: Day) {
    let r = b.rules.iter().find(|r| r.id == rule).unwrap().clone();
    let id = format!("{rule}:{due}");
    b.entries.push(Entry { planned: Some(id.clone()), category: r.category, ..Entry::new(Kind::Expense, r.amount, due, &r.account, &r.name) });
    b.answers.push(Answer { occurrence: id, on: due, added: true });
}

fn empty() -> Book {
    money::saved::Saved::default().book
}

fn now() -> (Book, Day) {
    let today = crate::device::today();
    let rule = Rule { made_on: today, ..bill("internet", "Internet", 249, "bills", today.add(4)) };
    let accounts = vec![account("cash", "Cash", Use::Spend, 300), account("bank", "Bank", Use::Spend, 1_500)];
    (Book { accounts, rules: vec![rule], entries: vec![expense(47, today, "cash", "Lunch", "food")], ..empty() }, today)
}

fn january() -> Book {
    Book {
        accounts: vec![account("cash", "Cash", Use::Spend, 300), account("bank", "Bank", Use::Spend, 1_200),
            account("savings", "Savings", Use::Save, 1_000), account("fund", "Fund", Use::Invest, 500)],
        rates: vec![Rate { from: jan(1), save: 10, invest: 5 }],
        rules: vec![bill("internet", "Internet", 249, "bills", jan(5)), bill("gym", "Gym", 150, "health", jan(28))],
        goals: vec![Goal { id: "laptop".into(), name: "Laptop".into(), target: 600_000, date: Some(Day::new(2027, 6, 30)), account: "savings".into() }],
        budgets: vec![Budget { category: "food".into(), amount: 60_000 }, Budget { category: "transport".into(), amount: 15_000 }, Budget { category: "fun".into(), amount: 4_000 }],
        ..empty()
    }
}

/// The book and the day it is opened on.
pub fn book(s: Sample) -> (Book, Day) {
    let (mut b, today) = match s {
        Sample::Now => now(),
        Sample::Empty => (empty(), jan(21)),
        Sample::Year => year(),
        Sample::Short => {
            let mut b = Book {
                accounts: vec![account("cash", "Cash", Use::Spend, 50)], rates: vec![Rate { from: jan(1), save: 10, invest: 5 }],
                rules: vec![Rule { account: "cash".into(), unit: None, ..bill("rent", "Rent", 300, "bills", jan(20)) }], ..empty()
            };
            b.entries.push(Entry { account: "cash".into(), ..salary(200, jan(1)) });
            (b, jan(4))
        }
        _ => {
            let mut b = january();
            b.entries.extend([salary(2_000, jan(1)), expense(47, jan(1), "bank", "Lunch", "food")]);
            let today = match s {
                Sample::First => 1,
                Sample::Question => 5,
                Sample::Simple => 20,
                _ => 21,
            };
            if today > 1 {
                b.entries.extend([aside(200, jan(2), "savings", Some("laptop")), aside(100, jan(2), "fund", None)]);
            }
            if today >= 20 {
                answer(&mut b, "internet", jan(5));
                b.people = vec![Person { id: "ahmed".into(), name: "أحمد".into(), due: None }, Person { id: "sara".into(), name: "Sara".into(), due: Some(jan(25)) }];
                b.entries.extend([
                    expense(60, jan(3), "bank", "Groceries", "food"), expense(25, jan(4), "bank", "Taxi", "transport"),
                    debt(Kind::Lent, 300, jan(6), "cash", "ahmed"), expense(120, jan(7), "bank", "Groceries", "food"),
                    debt(Kind::Borrowed, 200, jan(8), "bank", "sara"), expense(30, jan(9), "bank", "Taxi", "transport"),
                    debt(Kind::GotBack, 100, jan(10), "cash", "ahmed"), expense(50, jan(11), "bank", "Pharmacy", "health"),
                    expense(80, jan(12), "bank", "Dinner", "food"), expense(20, jan(13), "cash", "قهوة 2", "food"),
                    expense(90, jan(15), "bank", "Shoes", "shopping"), expense(40, jan(16), "bank", "Cinema", "fun"),
                    expense(150, jan(18), "bank", "Birthday gift", "gifts"), expense(30, jan(19), "cash", "Taxi", "transport"),
                    expense(60, jan(20), "bank", "Groceries", "food"),
                    Entry::new(Kind::ValueUp, 4_200, jan(20), "fund", ""),
                ]);
            }
            if matches!(s, Sample::Simple | Sample::Question) {
                // Only the basics: the 300 that went to Savings and Fund never came in.
                b.accounts.truncate(2);
                b.accounts[1].opening -= 30_000;
                b.entries.retain(|e| e.to.is_none() && e.account != "fund");
                (b.goals, b.budgets, b.rates) = (vec![], vec![], vec![]);
            }
            (b, jan(today))
        }
    };
    for (i, e) in b.entries.iter_mut().enumerate() {
        e.id = format!("s{i}");
    }
    (b, today)
}

/// Invented spending for 2026, to see full months.
fn year() -> (Book, Day) {
    let today = Day::new(2026, 12, 18);
    let start = Day::new(2026, 1, 1);
    let mut b = Book {
        accounts: vec![account("cash", "Cash", Use::Spend, 1_200), account("bank", "Bank", Use::Spend, 600),
            account("savings", "Savings", Use::Save, 1_000), account("fund", "Fund", Use::Invest, 500)],
        rates: vec![Rate { from: start, save: 10, invest: 5 }],
        rules: vec![bill("rent", "Rent", 1_200, "bills", Day::new(2026, 1, 3)), bill("internet", "Internet", 249, "bills", Day::new(2026, 1, 22)),
            bill("gym", "Gym", 150, "health", Day::new(2026, 1, 28))],
        goals: vec![Goal { id: "laptop".into(), name: "Laptop".into(), target: 600_000, date: Some(Day::new(2027, 6, 30)), account: "savings".into() }],
        budgets: vec![Budget { category: "food".into(), amount: 60_000 }, Budget { category: "transport".into(), amount: 20_000 }, Budget { category: "fun".into(), amount: 12_000 }],
        people: vec![Person { id: "ahmed".into(), name: "Ahmed".into(), due: None }, Person { id: "sara".into(), name: "Sara".into(), due: Some(Day::new(2027, 1, 20)) }],
        ..empty()
    };
    let mut seed: u32 = 2026;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f64 / u32::MAX as f64
    };
    let things = [("Lunch", "food", 20, 45), ("Groceries", "food", 30, 110), ("Coffee", "food", 8, 20), ("Taxi", "transport", 10, 30), ("Bus", "transport", 4, 8),
        ("Cinema", "fun", 30, 60), ("Pharmacy", "health", 20, 90), ("Clothes", "shopping", 60, 190), ("Gift", "gifts", 50, 120)];
    for date in (start.0..today.0).map(Day) {
        if date.ymd().2 == 1 {
            b.entries.extend([salary(4_000, date), aside(400, date, "savings", (date.ymd().1 > 6).then_some("laptop")), aside(200, date, "fund", None),
                aside(400, date, "cash", None)]);
        }
        for (rule, day) in [("rent", 3), ("internet", 22), ("gym", 28)] {
            if date.ymd().2 == day {
                answer(&mut b, rule, date);
            }
        }
        for _ in 0..(random() * 3.6) as u32 {
            let (name, category, low, high) = things[(random().powf(1.5) * things.len() as f64) as usize % things.len()];
            let amount = low + (random() * (high - low) as f64) as Cents;
            b.entries.push(expense(amount, date, if random() < 0.3 { "cash" } else { "bank" }, name, category));
        }
    }
    b.entries.extend([
        debt(Kind::Lent, 150, Day::new(2026, 12, 9), "bank", "ahmed"), debt(Kind::Borrowed, 200, Day::new(2026, 12, 11), "bank", "sara"),
        expense(1_200, Day::new(2026, 11, 14), "bank", "Trip", "travel"), expense(150, Day::new(2026, 12, 12), "bank", "Concert", "fun"),
        expense(35, today, "cash", "Lunch", "food"), expense(12, today, "cash", "Taxi", "transport"),
        Entry { category: Some("other".into()), ..Entry::new(Kind::Income, 6_000, today, "cash", "Old book sold") },
    ]);
    b.entries.last_mut().unwrap().counts = false;
    // A round number to check.
    b.accounts[1].opening += 124_000 - b.day(today).free;
    (b, today)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn free(s: Sample) -> Cents {
        let (mut b, today) = book(s);
        for r in &mut b.rates {
            r.save *= s.features().contains(&Feature::Saving) as i64;
            r.invest *= s.features().contains(&Feature::Investing) as i64;
        }
        b.day(today).free
    }

    #[test]
    fn samples_show_the_worked_numbers() {
        assert_eq!(free(Sample::January), 179_900);
        assert_eq!(free(Sample::Simple), 179_900);
        assert_eq!(free(Sample::First), 285_400);
        assert_eq!(free(Sample::Question), 275_400);
        assert_eq!(free(Sample::Short), -5_000);
        assert_eq!(free(Sample::Year), 124_000);
    }

    #[test]
    fn no_account_goes_below_zero() {
        for (s, name, _) in Sample::ALL.into_iter().skip(1) {
            let (b, today) = book(s);
            for day in (today.0 - 360..=today.0).map(Day) {
                for a in &b.accounts {
                    assert!(b.balance(&a.id, day) >= 0, "{name}, {} on {day}", a.name);
                }
            }
        }
    }
}
