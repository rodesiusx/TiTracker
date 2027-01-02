//! The money rules. Everything is calculated from the book, no total is stored.
use crate::book::*;
use crate::{Day, Period};

/// Half a centime rounds up.
pub fn pct_of(amount: Cents, pct: i64) -> Cents {
    (amount * pct + 50).div_euclid(100)
}

/// One day of a planned item. The id comes from the rule and the due date, so the same
/// question answered on two devices is one answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Occurrence {
    pub id: String,
    pub rule: String,
    pub income: bool,
    pub name: String,
    pub amount: Cents,
    pub account: String,
    pub category: Option<String>,
    pub counts: bool,
    pub due: Day,
    pub made_on: Day,
    pub settled_on: Option<Day>,
}

/// A word from the app on a day: the question on the day itself, or the reminder before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub on: Day,
    pub early: bool,
    pub item: Occurrence,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aside {
    pub target: Cents,
    pub done: Cents,
    pub left: Cents,
}

/// What is there on one day, and what it is already for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayView {
    pub date: Day,
    pub period: Period,
    pub spendable: Cents,
    pub planned_left: Cents,
    pub debts_due: Cents,
    /// What I owe that is not kept out of Free.
    pub borrowed: Cents,
    pub save: Aside,
    pub invest: Aside,
    pub reserved: Cents,
    pub free: Cents,
}

impl DayView {
    pub fn danger(&self) -> Cents {
        (-self.free).max(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Forecast {
    /// This many more days of records are needed.
    Wait(i32),
    Ready { per_day: Cents, middle: Cents, low: Cents, high: Cents, lowest: Option<Day> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoalView {
    pub saved: Cents,
    pub missing: Cents,
    pub each_month: Option<Cents>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvestView {
    pub put_in: Cents,
    pub value: Cents,
    pub difference: Cents,
    /// Since the start, never per year.
    pub percent: Option<f64>,
    pub typed_on: Option<Day>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals {
    pub income: Cents,
    pub expenses: Cents,
    pub not_recorded: Cents,
    /// Biggest first.
    pub categories: Vec<(String, Cents)>,
}

/// What one entry changes in one account.
pub fn effect(e: &Entry, account: &str) -> Cents {
    if e.kind == Kind::Move {
        let came = if e.to.as_deref() == Some(account) { e.amount } else { 0 };
        let left = if e.account == account { e.amount } else { 0 };
        return came - left;
    }
    match e.account == account {
        false => 0,
        true if e.kind.comes_in() => e.amount,
        true => -e.amount,
    }
}

impl Book {
    pub fn account(&self, id: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }
    fn usage(&self, id: &str) -> Option<Use> {
        self.account(id).map(|a| a.usage)
    }

    pub fn balance(&self, id: &str, date: Day) -> Cents {
        let opening = self.account(id).map_or(0, |a| a.opening);
        opening + self.entries.iter().filter(|e| e.date <= date).map(|e| effect(e, id)).sum::<Cents>()
    }
    /// In the accounts to spend from.
    pub fn spendable(&self, date: Day) -> Cents {
        self.accounts.iter().filter(|a| a.usage == Use::Spend).map(|a| self.balance(&a.id, date)).sum()
    }
    pub fn total(&self, date: Day) -> Cents {
        self.accounts.iter().map(|a| self.balance(&a.id, date)).sum()
    }
    pub fn net_worth(&self, date: Day) -> Cents {
        self.total(date) + self.people.iter().map(|p| self.person(&p.id, date)).sum::<Cents>()
    }

    /// Above 0 they owe me, below 0 I owe them.
    pub fn person(&self, id: &str, date: Day) -> Cents {
        let moved = self.entries.iter().filter(|e| e.date <= date && e.person.as_deref() == Some(id)).map(|e| match e.kind {
            Kind::Lent | Kind::PaidBack => e.amount,
            Kind::Borrowed | Kind::GotBack => -e.amount,
            _ => 0,
        });
        let closed = self.write_offs.iter().filter(|w| w.date <= date && w.person == id).map(|w| w.amount);
        moved.sum::<Cents>() + closed.sum::<Cents>()
    }

    /// Planned items due up to `until`, the first one on the start date itself.
    pub fn occurrences(&self, until: Day) -> Vec<Occurrence> {
        let mut out = Vec::new();
        for r in &self.rules {
            let stop = r.end.map_or(until, |e| e.min(until));
            for k in 0..20_000 {
                let n = k * r.every.max(1) as i32;
                let due = match r.unit {
                    None => r.start,
                    Some(Unit::Day) => r.start.add(n),
                    Some(Unit::Week) => r.start.add(7 * n),
                    Some(Unit::Month) => r.start.months_later(n),
                    Some(Unit::Year) => r.start.months_later(12 * n),
                };
                if due > stop {
                    break;
                }
                let id = format!("{}:{}", r.id, due);
                let settled_on = self.answers.iter().find(|a| a.occurrence == id).map(|a| a.on);
                out.push(Occurrence {
                    id, rule: r.id.clone(), income: r.income, name: r.name.clone(), amount: r.amount, account: r.account.clone(),
                    category: r.category.clone(), counts: r.counts, due, made_on: r.made_on, settled_on,
                });
                if r.unit.is_none() {
                    break;
                }
            }
        }
        out.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.id.cmp(&b.id)));
        out
    }

    /// What to say from one day to another about what has no answer yet.
    pub fn notices(&self, from: Day, to: Day, usual: u32) -> Vec<Notice> {
        let mut out = Vec::new();
        for item in self.occurrences(to.add(2)).into_iter().filter(|o| o.settled_on.is_none()) {
            let before = self.rules.iter().find(|r| r.id == item.rule).map_or(0, |r| r.days_before(usual)) as i32;
            if before > 0 {
                out.push(Notice { on: item.due.add(-before), early: true, item: item.clone() });
            }
            out.push(Notice { on: item.due, early: false, item });
        }
        out.retain(|n| from <= n.on && n.on <= to);
        out.sort_by_key(|n| n.on);
        out
    }

    /// The planned items whose money moved in these days, as it really moved.
    pub fn paid(&self, in_days: Period) -> Vec<Occurrence> {
        let mut out: Vec<_> = self.entries.iter().filter(|e| in_days.from <= e.date && e.date <= in_days.to).filter_map(|e| {
            let id = e.planned.clone()?;
            let (rule, due) = id.rsplit_once(':')?;
            let (rule, due) = (rule.to_string(), Day::parse(due)?);
            let old = self.rules.iter().find(|r| r.id == rule);
            Some(Occurrence {
                income: e.kind == Kind::Income, name: if e.name.is_empty() { old.map_or(String::new(), |r| r.name.clone()) } else { e.name.clone() },
                amount: e.amount, account: e.account.clone(), category: e.category.clone(), counts: e.counts, due,
                made_on: old.map_or(e.date, |r| r.made_on), settled_on: Some(e.date), id, rule,
            })
        }).collect();
        out.sort_by(|a, b| a.settled_on.cmp(&b.settled_on).then_with(|| a.id.cmp(&b.id)));
        out
    }

    pub fn rate(&self, date: Day) -> Rate {
        self.rates.iter().rfind(|r| r.from <= date).copied().unwrap_or(Rate { from: date, save: 0, invest: 0 })
    }

    fn aside(&self, usage: Use, p: Period, date: Day) -> Aside {
        let mut by_rate: Vec<(i64, Cents)> = Vec::new();
        let mut done = 0;
        for e in self.entries.iter().filter(|e| p.from <= e.date && e.date <= date) {
            match e.kind {
                Kind::Income if e.counts => {
                    let r = self.rate(e.date);
                    let pct = if usage == Use::Save { r.save } else { r.invest };
                    match by_rate.iter_mut().find(|x| x.0 == pct) {
                        Some(x) => x.1 += e.amount,
                        None => by_rate.push((pct, e.amount)),
                    }
                    if self.usage(&e.account) == Some(usage) {
                        done += e.amount;
                    }
                }
                Kind::Move if self.usage(&e.account) == Some(Use::Spend)
                    && e.to.as_deref().and_then(|t| self.usage(t)) == Some(usage) => done += e.amount,
                _ => {}
            }
        }
        let target = by_rate.iter().map(|(pct, income)| pct_of(*income, *pct)).sum::<Cents>();
        Aside { target, done, left: (target - done).max(0) }
    }

    /// Spending of a day that did not come from a planned item, from spend accounts.
    pub fn everyday(&self, date: Day) -> Cents {
        self.entries.iter()
            .filter(|e| e.date == date && e.kind == Kind::Expense && e.planned.is_none() && self.usage(&e.account) == Some(Use::Spend))
            .map(|e| e.amount).sum()
    }

    pub fn day(&self, date: Day) -> DayView {
        let period = date.period(self.start_day);
        let spendable = self.spendable(date);
        let planned_left: Cents = self.occurrences(period.to).iter()
            .filter(|o| !o.income && o.made_on <= date && o.settled_on.is_none_or(|s| s > date))
            .map(|o| o.amount).sum();
        let (mut debts_due, mut borrowed) = (0, 0);
        for p in &self.people {
            let owed = (-self.person(&p.id, date)).max(0);
            if p.due.is_some_and(|d| d <= period.to) { debts_due += owed } else { borrowed += owed }
        }
        let save = self.aside(Use::Save, period, date);
        let invest = self.aside(Use::Invest, period, date);
        // Bills and debts come before saving.
        let room = spendable - planned_left - debts_due;
        let reserved = (save.left + invest.left).min(room).max(0);
        let free = room - reserved;
        DayView { date, period, spendable, planned_left, debts_due, borrowed, save, invest, reserved, free }
    }

    pub fn first_day(&self) -> Option<Day> {
        self.entries.iter().map(|e| e.date).min()
    }

    /// End of the month. The average counts everyday spending only, planned items come on their own date.
    pub fn forecast(&self, date: Day) -> Forecast {
        let t = self.day(date);
        let rest = t.period.to.0 - date.0;
        let first = self.first_day().unwrap_or(date).0.max(date.0 - 90);
        let days: Vec<f64> = (first..date.0).map(|n| self.everyday(Day(n)) as f64).collect();
        if days.len() < 14 {
            return Forecast::Wait(14 - days.len() as i32);
        }
        let mean = days.iter().sum::<f64>() / days.len() as f64;
        let spread = (days.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (days.len() - 1) as f64).sqrt();
        let planned = self.occurrences(t.period.to);
        let open = || planned.iter().filter(|o| o.settled_on.is_none());
        let income = || open().filter(|o| o.income && o.due > date);
        let rate = self.rate(date);
        let aside = pct_of(income().filter(|o| o.counts).map(|o| o.amount).sum(), rate.save + rate.invest);
        let middle = (t.free + income().map(|o| o.amount).sum::<Cents>() - aside) as f64 - mean * rest as f64;
        let around = spread * (rest as f64).sqrt();

        // The lowest day on the way, only when it goes below 0.
        let mut lowest: Option<(Day, f64)> = None;
        for k in 1..=rest {
            let d = date.add(k);
            let bills: Cents = open().filter(|o| !o.income && o.due <= d).map(|o| o.amount).sum();
            let comes: Cents = income().filter(|o| o.due <= d).map(|o| o.amount).sum();
            let debts: Cents = self.people.iter().filter(|p| p.due.is_some_and(|x| x <= d)).map(|p| (-self.person(&p.id, date)).max(0)).sum();
            let has = (t.spendable - bills + comes - debts) as f64 - mean * k as f64;
            if has < 0.0 && lowest.is_none_or(|(_, x)| has < x) {
                lowest = Some((d, has));
            }
        }
        let round = |x: f64| (x + 0.5).floor() as Cents;
        Forecast::Ready {
            per_day: round(mean),
            middle: round(middle),
            low: ((middle - around) / 1000.0).floor() as Cents * 1000,
            high: ((middle + around) / 1000.0).ceil() as Cents * 1000,
            lowest: lowest.map(|x| x.0),
        }
    }

    pub fn goal(&self, g: &Goal, date: Day) -> GoalView {
        let saved: Cents = self.entries.iter()
            .filter(|e| e.date <= date && e.kind == Kind::Move && e.goal.as_deref() == Some(&g.id))
            .map(|e| if e.to.as_deref() == Some(&g.account) { e.amount } else { -e.amount }).sum();
        let missing = (g.target - saved).max(0);
        let each_month = g.date.map(|end| {
            let ((y, m, _), (ty, tm, _)) = (end.ymd(), date.ymd());
            let months = ((y - ty) * 12 + m as i32 - tm as i32 + 1).max(1) as Cents;
            (missing + months - 1) / months
        });
        GoalView { saved, missing, each_month }
    }

    /// Savings of an account that no goal holds.
    pub fn not_assigned(&self, account: &str, date: Day) -> Cents {
        let held: Cents = self.goals.iter().filter(|g| g.account == account).map(|g| self.goal(g, date).saved).sum();
        self.balance(account, date) - held
    }

    pub fn investing(&self, id: &str, date: Day) -> InvestView {
        let value = self.balance(id, date);
        let mine = || self.entries.iter().filter(|e| e.date <= date);
        let moved = |to: bool| -> Cents {
            mine().filter(|e| e.kind == Kind::Move && if to { e.to.as_deref() == Some(id) } else { e.account == id }).map(|e| e.amount).sum()
        };
        let put_in = self.account(id).map_or(0, |a| a.opening) + moved(true);
        let difference = value + moved(false) - put_in;
        InvestView {
            put_in, value, difference,
            percent: (put_in > 0).then(|| difference as f64 / put_in as f64 * 100.0),
            typed_on: mine().filter(|e| e.account == id && matches!(e.kind, Kind::ValueUp | Kind::ValueDown)).map(|e| e.date).max(),
        }
    }

    /// Income and expenses only. Moves, debts and value changes are left out.
    pub fn totals(&self, p: Period) -> Totals {
        let mut t = Totals::default();
        for e in self.entries.iter().filter(|e| p.has(e.date)) {
            match e.kind {
                Kind::Income => t.income += e.amount,
                Kind::FixDown => t.not_recorded += e.amount,
                Kind::Expense => {
                    t.expenses += e.amount;
                    let c = e.category.clone().unwrap_or_else(|| "other".into());
                    match t.categories.iter_mut().find(|x| x.0 == c) {
                        Some(x) => x.1 += e.amount,
                        None => t.categories.push((c, e.amount)),
                    }
                }
                _ => {}
            }
        }
        t.categories.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        t
    }
}

/// Whole percentages that add up to 100.
pub fn shares(values: &[Cents]) -> Vec<i64> {
    let all = values.iter().sum::<Cents>();
    if all == 0 {
        return vec![0; values.len()];
    }
    let mut out: Vec<i64> = values.iter().map(|v| v * 100 / all).collect();
    let mut rest: Vec<usize> = (0..values.len()).collect();
    rest.sort_by_key(|i| std::cmp::Reverse(values[*i] * 100 % all));
    for i in rest.into_iter().take((100 - out.iter().sum::<i64>()).max(0) as usize) {
        out[i] += 1;
    }
    out
}
