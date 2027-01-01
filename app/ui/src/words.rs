//! Every word the user reads, in one place, so the app can be translated later.
use money::{Cents, Day, Kind, Unit, missing, money, whole};

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

pub fn month_name(m: u32) -> &'static str {
    MONTHS[m as usize - 1]
}
pub fn short_month(m: u32) -> &'static str {
    &MONTHS[m as usize - 1][..3]
}
pub fn day_month(d: Day) -> String {
    let (_, m, day) = d.ymd();
    format!("{day} {}", month_name(m))
}
pub fn full_day(d: Day) -> String {
    format!("{} {}", DAYS[d.weekday()], day_month(d))
}
fn nth(d: Day) -> String {
    let n = d.ymd().2;
    let end = match n {
        11..=13 => "th",
        _ if n % 10 == 1 => "st",
        _ if n % 10 == 2 => "nd",
        _ if n % 10 == 3 => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}
fn many(n: i32, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

pub const AGREEMENT: [&str; 3] = [
    "T tracker only calculates and shows what you type. You decide everything about your money.",
    "The app gives no financial advice and takes no responsibility for your decisions, or for mistakes or lost data.",
    "Your data stays on your devices, so keep a backup.",
];

pub fn in_accounts(c: Cents, n: usize) -> String {
    format!("{} in {}", whole(c), many(n as i32, "account"))
}
pub fn per_day(c: Cents, to: Day) -> String {
    format!("{} a day until the {}", whole(c), nth(to))
}
pub fn left_today(c: Cents) -> String {
    if c >= 0 { format!("{} left today", whole(c)) } else { format!("{} over today", missing(-c)) }
}
pub fn spent_of(spent: Cents, allowance: Cents) -> String {
    format!("{} spent of {}", money(spent), whole(allowance))
}
pub fn rose_day(d: Day, spent: Cents, allowance: Cents) -> String {
    format!("{}, {}", day_month(d), spent_of(spent, allowance))
}
pub fn over_have(c: Cents) -> String {
    format!("You spent {} more than you have.", missing(c))
}
pub fn short_bills(c: Cents, to: Day) -> String {
    format!("You are {} short for the bills until the {}.", missing(c), nth(to))
}
pub fn borrowed_part(c: Cents) -> String {
    format!("{} of this is borrowed money.", money(c))
}
pub fn ask(name: &str, c: Cents) -> String {
    format!("{name}, {}. Add it?", money(c))
}
pub fn set_aside(c: Cents, place: &str) -> String {
    format!("Set aside {} in {place}", money(c))
}
pub fn set_aside_part(c: Cents, all: Cents) -> String {
    format!("You can set aside {} of {} now", money(c), money(all))
}
pub fn in_days(n: i32) -> String {
    match n {
        0 => "today".into(),
        1 => "tomorrow".into(),
        n if n < 0 => format!("{} ago", many(-n, "day")),
        n => format!("in {n} days"),
    }
}
pub fn every(unit: Option<Unit>, n: u32) -> String {
    let u = match unit {
        None => return "once".into(),
        Some(Unit::Day) => "day",
        Some(Unit::Week) => "week",
        Some(Unit::Month) => "month",
        Some(Unit::Year) => "year",
    };
    if n > 1 { format!("every {n} {u}s") } else { format!("every {u}") }
}
pub fn of(a: Cents, b: Cents) -> String {
    format!("{} of {}", money(a), money(b))
}
pub fn left(c: Cents) -> String {
    if c >= 0 { format!("{} left", money(c)) } else { format!("{} over", money(-c)) }
}
pub fn each_month(c: Cents, until: Day) -> String {
    format!("{} a month until {}", money(c), day_month(until))
}
pub fn person(c: Cents) -> String {
    match c {
        0 => "even".into(),
        c if c > 0 => format!("owes you {}", money(c)),
        c => format!("you owe {}", money(-c)),
    }
}
pub fn since_start(p: f64) -> String {
    format!("{p:+.1}% since the start")
}
pub fn between(a: Cents, b: Cents) -> String {
    format!("At the end of the month: between {} and {}.", whole(a), whole(b))
}
pub fn more_days(n: i32) -> String {
    format!("{n} more {} and we can guess the end of the month.", if n == 1 { "day" } else { "days" })
}
pub fn under(n: usize) -> String {
    format!("{} under the limit", many(n as i32, "day"))
}
pub fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Expense => "Expense",
        Kind::Income => "Income",
        Kind::Move => "Move",
        Kind::Borrowed => "You borrowed",
        Kind::Lent => "You lent",
        Kind::PaidBack => "You paid back",
        Kind::GotBack => "Paid you back",
        Kind::FixUp | Kind::FixDown => "Correction",
        Kind::ValueUp | Kind::ValueDown => "New value",
    }
}
