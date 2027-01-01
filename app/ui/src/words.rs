//! Every word the user reads, in one place, so the app can be translated later.
use money::{Cents, Day, Group, Kind, Unit, Use, missing, money, whole};

// ---- dates ----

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
/// With the year, when it is not this one.
pub fn past_day(d: Day, today: Day) -> String {
    let y = d.ymd().0;
    if y == today.ymd().0 { day_month(d) } else { format!("{} {y}", day_month(d)) }
}
fn in_days(n: i32) -> String {
    match n {
        0 => "today".into(),
        1 => "tomorrow".into(),
        -1 => "1 day ago".into(),
        n if n < 0 => format!("{} days ago", -n),
        n => format!("in {n} days"),
    }
}
pub fn due(d: Day, today: Day) -> String {
    let n = d.0 - today.0;
    if n > 30 { full_day(d) } else { format!("{}, {}", full_day(d), in_days(n)) }
}
pub fn was_due(d: Day) -> String {
    format!("It was due on {}.", full_day(d))
}

/// Keeps an Arabic name from mixing with the words and numbers around it.
fn name(s: &str) -> String {
    format!("\u{2068}{s}\u{2069}")
}

// ---- pages ----

pub const TODAY: &str = "Today";
pub const BILLS: &str = "Bills";
pub const ACCOUNTS: &str = "Accounts";
pub const MORE: &str = "More";
pub const REPORTS: &str = "Reports";
pub const YOUR_MONTHS: &str = "Your months";
pub const EXTRAS: &str = "Extras";
pub const SETTINGS: &str = "Settings";
pub const EXAMPLES: &str = "Examples (only in this preview)";
pub const SEARCH: &str = "Search";
pub const PAGES: &str = "Pages";

// ---- buttons ----

pub const ADD: &str = "Add";
pub const SAVE: &str = "Save";
pub const DELETE: &str = "Delete";
pub const CLOSE: &str = "Close";
pub const UNDO: &str = "Undo";
pub const CHANGE: &str = "Change";
pub const NOT_THIS_TIME: &str = "Not this time";
pub const NOT_NOW: &str = "Not now";
pub const CHANGE_AMOUNT: &str = "Change amount";
pub const MOVE: &str = "Move";
pub const MOVE_MONEY: &str = "Move money";

// ---- first opening ----

pub const BEFORE: &str = "Before you start";
pub const AGREEMENT: [&str; 3] = [
    "T tracker only calculates and shows what you type. You decide everything about your money.",
    "The app gives no financial advice and takes no responsibility for your decisions, or for mistakes or lost data.",
    "Your data stays on your devices, so keep a backup.",
];
pub const AGREE: &str = "I have read this and I agree";
pub const CONTINUE: &str = "Continue";

// ---- today ----

pub const CAN_SPEND: &str = "You can spend today";
pub const ARE_MISSING: &str = "You are missing";
pub const DIRHAMS: &str = "dirhams";
pub const SPENT: &str = "dirhams spent";
pub const ADD_EXPENSE: &str = "Add expense";
pub const FIRST_EXPENSE: &str = "Add your first expense";
pub const TYPE_CASH: &str = "Type how much cash you have";
pub const BACK_TO_TODAY: &str = "Back to today";
pub const ROSE: &str = "Each petal is one day. A long petal means you spent little that day. Grey petals are days that have not come yet.";
pub const DAYS_OF_MONTH: &str = "Days of the month";
pub const NOTHING_TODAY: &str = "Nothing today yet.";
pub const NOTHING_THAT_DAY: &str = "Nothing on this day.";

pub fn left_until(c: Cents, to: Day) -> String {
    format!("{} left until {}", whole(c), day_month(to))
}
pub fn over_today(c: Cents) -> String {
    format!("You spent {} more than today's part.", missing(c))
}
pub fn that_day(allowance: Cents) -> String {
    format!("You could spend {} that day.", whole(allowance))
}
pub fn rose_day(d: Day, spent: Cents, allowance: Cents) -> String {
    format!("{}, {} spent of {}", day_month(d), money(spent), whole(allowance))
}
pub fn over_have(c: Cents) -> String {
    format!("You spent {} more than you have.", missing(c))
}
pub fn short_bills(c: Cents, to: Day) -> String {
    format!("You are {} short for the bills until {}.", missing(c), day_month(to))
}
pub fn ask(what: &str, c: Cents) -> String {
    format!("{}, {}. Add it?", name(what), money(c))
}
pub const UNUSUAL: &str = "Do you expect an expense this month that you do not usually have? For example a trip, a birthday, Eid.";
pub const YES_ADD: &str = "Yes, add it";
pub const NO: &str = "No";
pub fn set_aside(c: Cents, all: Cents, place: Option<&str>, usage: Use) -> String {
    let place = place.map_or_else(|| if usage == Use::Save { "savings".into() } else { "investments".into() }, name);
    if c < all { format!("You can set aside {} of {} now. Move it to {place}?", money(c), money(all)) } else { format!("Set aside {} in {place}?", money(c)) }
}

// ---- why this number ----

pub const WHY: &str = "Why this number";
pub const IN_ACCOUNTS_TO_SPEND: &str = "Money you can use";
pub const BILLS_TO_COME: &str = "Bills still to come";
pub const DEBTS_TO_PAY: &str = "Debts to pay back this month";
pub const TO_SET_ASIDE: &str = "To set aside";
pub const BEFORE_TODAY: &str = "Before what you spent today";
pub const SPENT_TODAY: &str = "Spent today";
pub fn until(to: Day) -> String {
    format!("Left until {}", day_month(to))
}
pub fn divided(days: i32) -> String {
    if days == 1 { "For the last day".into() } else { format!("Divided by the {days} days left") }
}
pub fn borrowed_part(c: Cents) -> String {
    format!("{} of this money is borrowed.", money(c))
}

// ---- entries ----

pub const INCOME: &str = "Income";
pub const OTHER: &str = "Other";
pub fn move_between(a: &str, b: &str) -> String {
    format!("{} to {}", name(a), name(b))
}
pub fn move_for(goal: &str) -> String {
    format!("Move, for {}", name(goal))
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

// ---- the + sheet ----

pub const EDIT: &str = "Edit";
pub const AMOUNT: &str = "Amount";
pub const NAME: &str = "Name";
pub const ACCOUNT: &str = "Account";
pub const CATEGORY: &str = "Category";
pub const DATE: &str = "Date";
pub const NOTE: &str = "Note";
pub const FROM: &str = "From";
pub const TO: &str = "To";
pub const WHO: &str = "Who";
pub const DEBT: &str = "Debt";
pub const SOMETHING_ELSE: &str = "Something else";
pub const COUNTS: &str = "Counts for saving";
pub const PAY_BACK_BY: &str = "Pay back by (optional)";
pub const FOR_GOAL: &str = "For a goal";
pub const NONE: &str = "None";
pub const I_LENT: &str = "I lent";
pub const I_BORROWED: &str = "I borrowed";
pub const THEY_PAID: &str = "They paid me back";
pub const I_PAID: &str = "I paid back";
pub const LENT_MORE: &str = "I lent more";
pub const BORROWED_MORE: &str = "I borrowed more";
/// The answers already chosen, in one line.
pub fn chosen(income: bool, d: Option<Day>, today: Day, account: &str, category: &str) -> String {
    let day = match d {
        Some(d) if d == today => "Today".into(),
        Some(d) => day_month(d),
        None => "No date".into(),
    };
    format!("{day}, {} {}, {category}", if income { "to" } else { "from" }, name(account))
}

pub fn from_for(income: bool, account: &str, category: &str) -> String {
    format!("{} {}, {category}", if income { "To" } else { "From" }, name(account))
}

pub const ADDED: &str = "Added";
pub const NOT_ADDED: &str = "Not added";
pub const SAVED: &str = "Saved";
pub const DELETED: &str = "Deleted";
pub const WILL_ASK: &str = "We will ask you on that day.";
pub const THE_SAME: &str = "It is the same.";

pub const NEED_AMOUNT: &str = "Type an amount, like 20 or 12.50.";
pub const NEED_NAME: &str = "Type a name.";
pub const NEED_DATE: &str = "Choose a date.";
pub const NEED_LATE_DATE: &str = "Choose a date after the year 2000.";
pub const NEED_PAST_DATE: &str = "Choose today or a day before.";
pub const NEED_TWO_ACCOUNTS: &str = "Choose two different accounts.";
pub const NEED_1_99: &str = "Choose a number from 1 to 99.";
pub const NEED_0_100: &str = "Type a whole number from 0 to 100.";
pub const AT_MOST_100: &str = "Saving and investing together can be 100 at most.";
pub const GOAL_ELSEWHERE: &str = "This goal is in another account.";
pub const GOALS_HOLD_MORE: &str = "Your goals hold more than that account would have. Choose the goal this money comes from.";

// ---- the file ----

pub fn not_saved(why: &str) -> String {
    format!("This was not saved. {why}")
}
pub const NOT_OPEN: &str = "Your data did not open";
pub const NOT_OPEN_MORE: &str = "Nothing was changed or deleted. Close the app and open it again.";

// ---- bills ----

pub const ADD_BILL: &str = "Add a bill";
pub const BILL: &str = "Bill";
pub const NO_BILLS: &str = "Add a bill or a subscription, like rent or internet. The app asks you on its day.";
pub const ITS_DAY: &str = "Day";
pub const REPEATS: &str = "Repeats";
pub const EVERY_N: &str = "Every (number)";
pub const REPEAT: [(&str, &str); 5] = [("month", "Every month"), ("", "Only once"), ("week", "Every week"), ("year", "Every year"), ("day", "Every day")];
pub fn unit(u: Option<Unit>) -> &'static str {
    match u {
        None => "",
        Some(Unit::Day) => "day",
        Some(Unit::Week) => "week",
        Some(Unit::Month) => "month",
        Some(Unit::Year) => "year",
    }
}

// ---- accounts and people ----

pub const IN_ALL: &str = "dirhams in your accounts";
pub const NEW_ACCOUNT: &str = "New account";
pub const FOR_SAVING: &str = "Savings, not counted in what you can spend";
pub const FOR_INVESTING: &str = "Investment, not counted in what you can spend";
pub const BELOW_ZERO: &str = "Below zero. Open it to correct it.";
pub const PEOPLE: &str = "People";
pub const ENTRIES: &str = "Entries";
pub const HISTORY: &str = "History";
pub const NO_ENTRIES: &str = "Nothing here yet.";
pub const NO_ACCOUNT: &str = "This account is not here any more.";
pub const NO_PERSON: &str = "This person is not here any more.";
pub const COUNT_CASH: &str = "Count your cash";
pub const CORRECT: &str = "Correct the amount";
pub const TYPE_VALUE: &str = "Type the value today";
pub const HOW_MUCH_NOW: &str = "How much is there now?";
pub const USE: &str = "Use";
pub const USES: [(&str, &str); 3] = [("spend", "To spend"), ("save", "Savings"), ("invest", "Investment")];
pub const IN_IT_NOW: &str = "What is in it now";
pub const PUT_IN: &str = "Put in";
pub const VALUE_NOW: &str = "Value now";
pub const DIFFERENCE: &str = "Difference";
pub const NOT_ASSIGNED: &str = "Not assigned to a goal";
pub fn typed_on(d: Day) -> String {
    format!("You typed it on {}", day_month(d))
}
pub fn since_start(p: f64) -> String {
    format!("{p:+.1}% since the start")
}
pub fn debt(who: &str, c: Cents) -> String {
    if c >= 0 { format!("{} owes you", name(who)) } else { format!("You owe {}", name(who)) }
}
pub fn owes(c: Cents) -> &'static str {
    match c {
        0 => "You are even",
        c if c > 0 => "dirhams they owe you",
        _ => "dirhams you owe",
    }
}
pub fn pay_back_by(d: Day) -> String {
    format!("Pay back by {}", day_month(d))
}
pub fn app_has(c: Cents, invest: bool) -> String {
    format!("The app has {}. The difference is saved as a {}.", money(c), if invest { "change of value" } else { "correction" })
}

pub const STARTED_WITH: &str = "What you had at the start";
pub const EDIT_ACCOUNT: &str = "Name and use";
pub const HIDE_ACCOUNT: &str = "Hide this account";
pub const HIDDEN: &str = "Hidden";
pub const SHOW_AGAIN: &str = "Show again";
pub const IS_HIDDEN: &str = "It is hidden. Its entries are kept.";
pub const ACCOUNT_HAS_PLANS: &str = "A bill or a goal uses this account. Change that first.";
pub const ACCOUNT_IS_LAST: &str = "This is your only account to spend from.";
pub fn account_has_money(c: Cents) -> String {
    format!("There is still {} in it. Move it first.", money(c))
}

// ---- search ----

pub const SEARCH_FOR: &str = "A name, a note, a person or an amount";
pub const FILTERS: &str = "Filters";
pub const CLEAR: &str = "Clear the filters";
pub const KIND: &str = "Kind";
pub const ALL: &str = "All";
pub const GROUPS: [(Group, &str); 5] = [(Group::Expense, "Expenses"), (Group::Income, "Income"), (Group::Move, "Moves"), (Group::Debt, "Debts"), (Group::Correction, "Corrections")];
pub const NOT_FOUND: &str = "Nothing found.";
pub const SHOW_MORE: &str = "Show more";
pub fn found(n: usize, spent: Cents, came: Cents) -> String {
    let mut s = format!("{n} {}", if n == 1 { "entry" } else { "entries" });
    if spent > 0 {
        s += &format!(", {} spent", money(spent));
    }
    if came > 0 {
        s += &format!(", {} income", money(came));
    }
    s
}

// ---- categories ----

pub const CATEGORIES: &str = "Categories";
pub const NEW_CATEGORY: &str = "New category";
pub const ADD_CATEGORY: &str = "Add a category";
pub const HIDE: &str = "Hide";
pub const NAME_TAKEN: &str = "There is already one with this name.";
pub const FOR: &str = "For";
pub const IS_EXPENSE: &str = "Expense";

// ---- your months ----

pub fn spent_in(m: u32) -> String {
    format!("dirhams spent in {}", month_name(m))
}
pub fn less_than(now: Cents, before: Cents, m: u32) -> String {
    match before - now {
        0 => format!("The same as in {}.", month_name(m)),
        d if d > 0 => format!("{} less than in {}.", whole(d), month_name(m)),
        d => format!("{} more than in {}.", whole(-d), month_name(m)),
    }
}
pub fn in_month(m: u32, c: Cents) -> String {
    format!("{}: {}", month_name(m), money(c))
}
pub const TAP_A_MONTH: &str = "Tap a month to see it.";
pub const EXPENSES: &str = "Expenses";
pub const IN_AND_OUT: &str = "In and out";
pub const WHERE_IT_WENT: &str = "Where it went";
pub const NOT_RECORDED: &str = "Not recorded";
pub const NO_MONTH: &str = "Nothing to show yet. Add your first expense.";
pub const ALL_TOGETHER: &str = "All together";
pub const NET_WORTH: &str = "Net worth";
pub const NET_WORTH_IS: &str = "Your accounts, plus what people owe you, minus what you owe";

// ---- extras ----

pub const EXTRAS_ARE: &str = "Turn on only what you need. Turning one off keeps its data.";
pub const SAVING: (&str, &str) = ("Saving", "Set aside a part of each income.");
pub const INVESTING: (&str, &str) = ("Investing", "Put a part of each income in investments, and see if they grow.");
pub const GOALS: (&str, &str) = ("Goals", "Save for one thing, like a laptop.");
pub const BUDGETS: (&str, &str) = ("Budgets", "Set a limit for a category, like Food.");
pub const FORECAST: (&str, &str) = ("End of month", "Guess how much will be left at the end of the month.");
pub const LEFT_TO_SET_ASIDE: &str = "dirhams to set aside this month";
pub const NEXT_INCOME: &str = "It starts with your next income. We will tell you how much to set aside.";
pub const HOW_MUCH_ASIDE: &str = "How much of each income?";
pub const ANOTHER: &str = "Another number, %";
pub const OFF: &str = "Off";
pub fn done_of(done: Cents, target: Cents) -> String {
    format!("{} of {} done this month", money(done), money(target))
}
pub const NO_SAVINGS: &str = "You need an account for it first.";
pub const ADD_GOAL: &str = "Add a goal";
pub const GOAL: &str = "Goal";
pub const TARGET: &str = "How much you need";
pub const BY: &str = "By (optional)";
pub const ADD_BUDGET: &str = "Add a budget";
pub const BUDGET: &str = "Budget";
pub const LIMIT: &str = "Limit for a month";
pub const FEW_BUDGETS: &str = "One to three budgets usually work better.";
pub fn of(a: Cents, b: Cents) -> String {
    format!("{} of {}", money(a), money(b))
}
pub fn left(c: Cents) -> String {
    if c >= 0 { format!("{} left", money(c)) } else { format!("{} over", money(-c)) }
}
pub fn each_month(c: Cents, until: Day) -> String {
    format!("{} a month until {}", money(c), day_month(until))
}
pub fn guess_for(to: Day) -> String {
    format!("On {} you will probably have", day_month(to))
}
pub fn between(a: Cents, b: Cents) -> String {
    format!("{} to {}", whole(a), whole(b))
}
pub fn about_a_day(c: Cents) -> String {
    format!("You spend about {} a day, and your bills are counted.", whole(c))
}
pub fn run_out(d: Day) -> String {
    format!("You may run out around {}.", day_month(d))
}
pub fn more_days(n: i32) -> String {
    format!("{n} more {} and we can guess.", if n == 1 { "day" } else { "days" })
}

// ---- settings ----

pub const REMIND: &str = "Remind me before a bill";
pub const REMINDERS: [(u32, &str); 3] = [(1, "1 day before"), (2, "2 days before"), (0, "Off")];
pub const QUICK: &str = "Quick buttons";
pub const USUAL_AMOUNT: &str = "Usual amount";
pub const ADD_BUTTON: &str = "Add a button";
pub const THE_AGREEMENT: &str = "The agreement";
pub fn agreed_on(d: Day) -> String {
    format!("You agreed on {}", day_month(d))
}
pub fn delete_this(s: &str) -> String {
    format!("Delete {s}")
}
pub const LATER_SETTINGS: &str = "Devices and sync, backup and password come in the next steps.";
pub const LATER_REPORTS: &str = "PDF and Excel reports come in the next steps.";
pub const EXAMPLES_ARE: &str = "These numbers are examples. What you add here is not kept.";
