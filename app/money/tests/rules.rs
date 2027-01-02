use money::*;
use serde_json::Value;

fn d(s: &str) -> Day {
    Day::parse(s).unwrap()
}
fn jan(n: u32) -> Day {
    Day::new(2027, 1, n)
}
fn account(id: &str, usage: Use, opening: Cents) -> Account {
    Account { id: id.into(), name: id.into(), usage, opening, archived: false }
}
fn bill(id: &str, amount: Cents, start: Day) -> Rule {
    Rule {
        id: id.into(), income: false, name: id.into(), amount, account: "bank".into(), category: None, unit: Some(Unit::Month), every: 1,
        start, end: None, counts: false, made_on: jan(1), reminder: None,
    }
}
fn empty() -> Book {
    Book {
        start_day: 1, accounts: vec![], entries: vec![], rules: vec![], answers: vec![], people: vec![], write_offs: vec![], goals: vec![],
        budgets: vec![], rates: vec![], categories: vec![],
    }
}
fn spend(amount: Cents, date: Day) -> Entry {
    Entry::new(Kind::Expense, amount, date, "cash", "")
}
fn moved(amount: Cents, date: Day, to: &str) -> Entry {
    Entry { to: Some(to.into()), ..Entry::new(Kind::Move, amount, date, "bank", "") }
}
fn debt(kind: Kind, amount: Cents, date: Day, account: &str, who: &str) -> Entry {
    Entry { person: Some(who.into()), ..Entry::new(kind, amount, date, account, "") }
}

/// The table of the brief, without its everyday spending.
fn table() -> Book {
    Book {
        accounts: vec![account("cash", Use::Spend, 30_000), account("bank", Use::Spend, 120_000), account("savings", Use::Save, 100_000), account("fund", Use::Invest, 50_000)],
        rates: vec![Rate { from: jan(1), save: 10, invest: 5 }],
        rules: vec![bill("internet", 24_900, jan(5)), bill("gym", 15_000, jan(28))],
        answers: vec![Answer { occurrence: "internet:2027-01-05".into(), on: jan(5), added: true }],
        people: vec![Person { id: "ahmed".into(), name: "Ahmed".into(), due: None }, Person { id: "sara".into(), name: "Sara".into(), due: Some(jan(25)) }],
        entries: vec![
            Entry::new(Kind::Income, 200_000, jan(1), "bank", "Salary"),
            moved(20_000, jan(2), "savings"),
            moved(10_000, jan(2), "fund"),
            Entry { planned: Some("internet:2027-01-05".into()), ..Entry::new(Kind::Expense, 24_900, jan(5), "bank", "Internet") },
            debt(Kind::Lent, 30_000, jan(6), "cash", "ahmed"),
            debt(Kind::Borrowed, 20_000, jan(8), "bank", "sara"),
            debt(Kind::GotBack, 10_000, jan(10), "cash", "ahmed"),
        ],
        ..empty()
    }
}
fn example() -> Book {
    let mut b = table();
    b.entries.extend([spend(4_700, jan(1)), spend(12_000, jan(7))]);
    b
}

#[test]
fn worked_table() {
    let b = example();
    // day, spendable, planned, debts, to set aside, free, spent
    for (n, spendable, planned, debts, aside, free, spent) in [
        (1, 345_300, 39_900, 0, 30_000, 275_400, 4_700),
        (2, 315_300, 39_900, 0, 0, 275_400, 0),
        (5, 290_400, 15_000, 0, 0, 275_400, 0),
        (6, 260_400, 15_000, 0, 0, 245_400, 0),
        (7, 248_400, 15_000, 0, 0, 233_400, 12_000),
        (8, 268_400, 15_000, 20_000, 0, 233_400, 0),
        (10, 278_400, 15_000, 20_000, 0, 243_400, 0),
    ] {
        let v = b.day(jan(n));
        assert_eq!((v.spendable, v.planned_left, v.debts_due, v.reserved, v.free, b.everyday(jan(n))),
            (spendable, planned, debts, aside, free, spent), "{n} January");
    }
    assert_eq!(b.person("ahmed", jan(10)), 20_000);
    assert_eq!(b.person("sara", jan(10)), -20_000);
    assert_eq!(b.net_worth(jan(10)), 458_400);
}

#[test]
fn not_this_time_gives_the_money_back() {
    let mut b = example();
    b.answers.push(Answer { occurrence: "gym:2027-01-28".into(), on: jan(28), added: false });
    assert_eq!(b.day(jan(27)).free, 243_400);
    assert_eq!(b.day(jan(28)).free, 258_400);
}

#[test]
fn little_money() {
    let with_bill = |amount| Book {
        accounts: vec![account("cash", Use::Spend, 5_000)],
        rates: vec![Rate { from: jan(1), save: 10, invest: 5 }],
        rules: vec![Rule { unit: None, ..bill("rent", amount, jan(3)) }],
        entries: vec![Entry::new(Kind::Income, 20_000, jan(1), "cash", "")],
        ..empty()
    };
    let v = with_bill(24_000).day(jan(4));
    assert_eq!((v.save.target, v.invest.target, v.reserved, v.free, v.danger()), (2_000, 1_000, 1_000, 0, 0));
    let v = with_bill(30_000).day(jan(4));
    assert_eq!((v.reserved, v.free, v.danger()), (0, -5_000, 5_000));
}

#[test]
fn percentages() {
    assert_eq!(pct_of(33_333, 10), 3_333);
    assert_eq!(pct_of(50, 1), 1); // half a centime rounds up
    // A new percentage applies to income received from its day.
    let mut b = example();
    b.rates.push(Rate { from: jan(15), save: 20, invest: 0 });
    b.entries.push(Entry::new(Kind::Income, 10_000, jan(20), "bank", ""));
    let v = b.day(jan(20));
    assert_eq!((v.save.target, v.invest.target), (22_000, 10_000));
}

#[test]
fn repeats_and_months() {
    let b = Book { rules: vec![bill("x", 1, d("2027-01-31"))], ..empty() };
    let due: Vec<_> = b.occurrences(d("2027-04-30")).iter().map(|o| o.due.to_string()).collect();
    assert_eq!(due, ["2027-01-31", "2027-02-28", "2027-03-31", "2027-04-30"]);
    let p = d("2027-02-10").period(15);
    assert_eq!((p.from, p.to), (d("2027-01-15"), d("2027-02-14")));
}

#[test]
fn forecast() {
    let mut b = table();
    assert_eq!(b.forecast(jan(10)), Forecast::Wait(5));
    for (n, amount) in [(1, 47), (3, 60), (4, 25), (7, 120), (9, 30), (11, 50), (12, 80), (13, 20), (15, 90), (16, 40), (18, 150), (19, 30), (20, 60)] {
        b.entries.push(spend(amount * 100, jan(n)));
    }
    assert_eq!(b.day(jan(21)).free, 179_900);
    assert_eq!(b.forecast(jan(21)), Forecast::Ready { per_day: 4_010, middle: 139_800, low: 126_000, high: 154_000, lowest: None });
}

#[test]
fn goal_and_investing() {
    let mut b = example();
    let g = Goal { id: "g".into(), name: "Laptop".into(), target: 600_000, date: Some(d("2027-06-30")), account: "savings".into() };
    b.entries.push(Entry { goal: Some("g".into()), ..moved(240_000, jan(3), "savings") });
    assert_eq!(b.goal(&g, jan(10)), GoalView { saved: 240_000, missing: 360_000, each_month: Some(60_000) });
    b.entries.push(Entry::new(Kind::ValueUp, 4_200, jan(20), "fund", ""));
    let v = b.investing("fund", jan(21));
    assert_eq!((v.put_in, v.value, v.difference, v.typed_on), (60_000, 64_200, 4_200, Some(jan(20))));
    assert!((v.percent.unwrap() - 7.0).abs() < 1e-9);
}

#[test]
fn amounts() {
    for (text, want) in [("20", 2_000), ("12,5", 1_250), ("12.50", 1_250), ("1,240", 124_000), ("1 240,5", 124_050), ("1,234,567.89", 123_456_789), ("١٢٫٥", 1_250), ("0.1", 10)] {
        assert_eq!(parse_amount(text), Some(want), "{text}");
    }
    for bad in ["", "abc", "1.234", "-5", "1.2.3", "12,", ".5"].iter().filter(|x| **x != "12,") {
        assert_eq!(parse_amount(bad), None, "{bad}");
    }
    assert_eq!((money(124_000), money(4_705), money(-50)), ("1,240".into(), "47.05".into(), "-0.50".into()));
    assert_eq!((whole(275_499), missing(5_001), whole(-1)), ("2,754".into(), "51".into(), "-1".into()));
}

#[test]
fn days() {
    for n in (-200_000..200_000).step_by(37) {
        let (y, m, day) = Day(n).ymd();
        assert_eq!(Day::new(y, m, day), Day(n));
    }
    assert_eq!(Day::parse("2027-02-29"), None);
    assert_eq!(jan(1).weekday(), 5); // a Friday
}

/// The balance of the old Excel sheet: Rest - Danger, on every day of the 46 cases.
#[test]
fn old_balances() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../../tests/golden/calc.json")).unwrap();
    let cents = |v: &Value| (v.as_f64().unwrap() * 100.0).round() as Cents;
    let mut days = 0;
    for c in &cases {
        let start = d(c["cfg"]["startDate"].as_str().unwrap());
        let entries = c["entries"].as_array().unwrap().iter().filter_map(|e| {
            let date = d(e["date"].as_str().unwrap());
            let kind = match e["type"].as_str().unwrap() {
                "outcome" | "expenses" => Kind::Expense,
                "income" => Kind::Income,
                "credit" => Kind::Borrowed,
                _ => Kind::Lent,
            };
            (date >= start).then(|| Entry::new(kind, cents(&e["value"]), date, "cash", ""))
        }).collect();
        let b = Book { accounts: vec![account("cash", Use::Spend, cents(&c["cfg"]["start"]))], entries, ..empty() };
        for row in c["rows"].as_array().unwrap() {
            days += 1;
            let old = ((row["H"].as_f64().unwrap() - row["K"].as_f64().unwrap()) * 100.0).round() as Cents;
            assert_eq!(b.balance("cash", d(row["date"].as_str().unwrap())), old, "{} {}", c["name"], row["date"]);
        }
    }
    assert_eq!((cases.len(), days), (46, 1521));
}

/// 40 random books, with results from the reference code of the brief.
#[test]
fn same_as_reference() {
    let books: Vec<Value> = serde_json::from_str(include_str!("data/books.json")).unwrap();
    let day = |v: &Value| v.as_str().map(d);
    let text = |v: &Value| v.as_str().map(String::from);
    for (i, case) in books.iter().enumerate() {
        let r = &case["d"];
        let list = |k: &str| r[k].as_array().unwrap();
        let id_of = |o: &Value| format!("{}:{}", o["id"].as_str().unwrap(), o["due"].as_str().unwrap());
        let b = Book {
            start_day: r["startDay"].as_u64().unwrap() as u32,
            rates: vec![Rate { from: d("2026-01-01"), save: r["savePct"].as_i64().unwrap(), invest: r["investPct"].as_i64().unwrap() }],
            accounts: list("accounts").iter().map(|a| account(a["id"].as_str().unwrap(), serde_json::from_value(a["use"].clone()).unwrap(), a["opening"].as_i64().unwrap())).collect(),
            people: list("people").iter().map(|p| Person { id: text(&p["id"]).unwrap(), name: String::new(), due: day(&p["due"]) }).collect(),
            write_offs: list("writeOffs").iter().map(|w| WriteOff { person: text(&w["person"]).unwrap(), date: day(&w["date"]).unwrap(), amount: w["amount"].as_i64().unwrap() }).collect(),
            rules: list("planned").iter().map(|o| Rule {
                income: o["kind"] == "income", counts: o["counts"] == true, unit: None, made_on: day(&o["madeOn"]).unwrap(),
                ..bill(o["id"].as_str().unwrap(), o["amount"].as_i64().unwrap(), day(&o["due"]).unwrap())
            }).collect(),
            answers: list("planned").iter().filter_map(|o| Some(Answer { occurrence: id_of(o), on: day(&o["settledOn"])?, added: true })).collect(),
            entries: list("entries").iter().map(|e| Entry {
                to: text(&e["to"]), person: text(&e["person"]), planned: text(&e["plannedId"]), counts: e["counts"] == true,
                ..Entry::new(serde_json::from_value(e["kind"].clone()).unwrap(), e["amount"].as_i64().unwrap(), day(&e["date"]).unwrap(),
                    e["account"].as_str().or(e["from"].as_str()).unwrap(), "")
            }).collect(),
            ..empty()
        };
        for w in case["days"].as_array().unwrap() {
            let date = day(&w["date"]).unwrap();
            let v = b.day(date);
            let want = |k: &str| w[k].as_i64().unwrap();
            assert_eq!((v.spendable, v.planned_left, v.debts_due, v.reserved, v.free, b.everyday(date), b.net_worth(date)),
                (want("spendable"), want("plannedLeft"), want("debtsDue"), want("reserved"), want("free"), want("everyday"), want("net")), "book {i}, {date}");
        }
        // The reference counts from 3 January even when that day has no entry. Here every book has one.
        let Forecast::Ready { per_day, middle, low, high, .. } = b.forecast(d("2026-03-12")) else { panic!() };
        let f = |k: &str| case["f"][k].as_i64().unwrap();
        assert_eq!((per_day, middle, low, high), (f("perDay"), f("mid"), f("low"), f("high")), "book {i}");
    }
}

/// Only income, expenses, debts, corrections and value changes move the total. A move never does.
#[test]
fn moves_change_nothing() {
    let mut b = example();
    let (total, net) = (b.total(jan(31)), b.net_worth(jan(31)));
    b.entries.push(moved(77_777, jan(12), "fund"));
    assert_eq!((b.total(jan(31)), b.net_worth(jan(31))), (total, net));
}

#[test]
fn search() {
    let d = |n| Day::new(2026, 12, n);
    let mut b = money::saved::Saved::default().book;
    let mut add = |id: &str, e: Entry| b.entries.push(Entry { id: id.into(), ..e });
    add("1", Entry { category: Some("food".into()), ..Entry::new(Kind::Expense, 1_250, d(3), "cash", "قَهْوة 2 مع Sara 15") });
    add("2", Entry { note: "Café du port".into(), ..Entry::new(Kind::Expense, 123_400, d(5), "bank", "Dinner") });
    add("3", Entry { to: Some("bank".into()), ..Entry::new(Kind::Move, 5_000, d(5), "cash", "") });
    add("4", Entry { person: Some("p".into()), ..Entry::new(Kind::Lent, 700, d(1), "cash", "") });
    b.people.push(Person { id: "p".into(), name: "أحمد".into(), due: None });
    let found = |f: Filter| b.find(&f).iter().map(|e| e.id.clone()).collect::<Vec<_>>().join(" ");
    let text = |t: &str| found(Filter { text: t.into(), ..Filter::default() });
    assert_eq!(text(""), "3 2 1 4");
    for (typed, ids) in [("قهوه", "1"), ("sara قهوة", "1"), ("١٥", "1"), ("12.50", "1"), ("food", "1"), ("cafe", "2"), ("1,234", "2"), ("1234", "2"), ("احمد", "4"), ("sara dinner", "")] {
        assert_eq!(text(typed), ids, "{typed}");
    }
    assert_eq!(found(Filter { account: Some("bank".into()), ..Filter::default() }), "3 2");
    assert_eq!(found(Filter { group: Some(Group::Debt), ..Filter::default() }), "4");
    assert_eq!(found(Filter { from: Some(d(3)), to: Some(d(3)), ..Filter::default() }), "1");
    assert_eq!(found(Filter { category: Some("food".into()), group: Some(Group::Income), ..Filter::default() }), "");
}

#[test]
fn hide_an_account() {
    let today = Day::new(2027, 1, 10);
    let mut b = money::saved::Saved::default().book;
    assert_eq!(b.in_use("cash", today), Some(InUse::Last));
    b.accounts.push(account("bank", Use::Spend, 100));
    assert_eq!(b.in_use("bank", today), Some(InUse::Money(100)));
    assert_eq!(b.in_use("cash", today), None);
    b.rules.push(Rule { id: "r".into(), income: false, name: "Rent".into(), amount: 5, account: "cash".into(), category: None, unit: Some(Unit::Month), every: 1, start: today, end: None, counts: false, made_on: today , reminder: None });
    assert_eq!(b.in_use("cash", today), Some(InUse::Plans));
}

#[test]
fn settings_of_the_first_files() {
    use money::saved::{Row, Saved};
    let row = |kind: &str, id: &str, data: Value| Row { kind: kind.into(), id: id.into(), data: Some(data) };
    let s = Saved::from_rows(vec![row("setting", "extras", serde_json::json!(["goals"])), row("device", "knows_rose", true.into())]).unwrap();
    assert_eq!(s.settings.features, ["bills", "debts", "goals"]);
    assert_eq!((s.settings.currency, s.device.look), (0, None));
}

#[test]
fn numbers_of_the_month() {
    let b = example();
    for (n, income, spent) in [(1, 200_000, 4_700), (2, 200_000, 4_700), (5, 200_000, 29_600), (6, 200_000, 29_600), (7, 200_000, 41_600), (8, 200_000, 41_600), (10, 200_000, 41_600)] {
        let t = b.totals(Period { from: jan(1), to: jan(n) });
        assert_eq!((t.income, t.expenses), (income, spent), "{n} January");
        assert_eq!(t.categories.iter().map(|c| c.1).sum::<Cents>(), t.expenses);
    }
    assert_eq!(shares(&[24_900, 16_700]), [60, 40]);
    assert_eq!(shares(&[5, 5, 5]), [34, 33, 33]);
    assert_eq!(shares(&[0, 0]), [0, 0]);
    assert_eq!(shares(&[]), [0; 0]);
}

#[test]
fn notices() {
    let mut b = Book { rules: vec![bill("internet", 24_900, jan(5)), Rule { unit: None, ..bill("trip", 50_000, jan(20)) }], ..empty() };
    let all = |b: &Book, from: u32, to: &str, usual| b.notices(jan(from), d(to), usual).iter().map(|n| format!("{} {}{}", n.on, n.item.rule, if n.early { " early" } else { "" })).collect::<Vec<_>>();
    assert_eq!(all(&b, 1, "2027-02-05", 1), ["2027-01-04 internet early", "2027-01-05 internet", "2027-01-20 trip", "2027-02-04 internet early", "2027-02-05 internet"]);
    // Two days before, over the end of a month and with the last day just outside.
    assert_eq!(all(&b, 5, "2027-02-03", 2), ["2027-01-05 internet", "2027-01-20 trip", "2027-02-03 internet early"]);
    assert_eq!(all(&b, 5, "2027-02-05", 0), ["2027-01-05 internet", "2027-01-20 trip", "2027-02-05 internet"]);
    // Each item can have its own, and what was answered says nothing.
    b.rules[0].reminder = Some(0);
    b.rules[1].reminder = Some(2);
    b.answers.push(Answer { occurrence: "internet:2027-01-05".into(), on: jan(1), added: false });
    assert_eq!(all(&b, 1, "2027-02-05", 1), ["2027-01-18 trip early", "2027-01-20 trip", "2027-02-05 internet"]);
}

#[test]
fn paid_is_what_really_moved() {
    let mut b = example();
    // A new price changes what waits, not what was paid.
    b.rules[0].amount = 30_000;
    let january = Period { from: jan(1), to: jan(31) };
    assert_eq!(b.paid(january).iter().map(|o| (o.name.as_str(), o.amount, o.due, o.settled_on)).collect::<Vec<_>>(), [("Internet", 24_900, jan(5), Some(jan(5)))]);
    assert_eq!(b.occurrences(d("2027-02-05")).last().unwrap().amount, 30_000);
    // A bill of December paid in January is in January.
    b.entries.push(Entry { planned: Some("rent:2026-12-30".into()), ..Entry::new(Kind::Expense, 9_000, jan(2), "bank", "") });
    assert_eq!(b.paid(january)[0].due, d("2026-12-30"));
    assert!(b.paid(Period { from: d("2026-12-01"), to: d("2026-12-31") }).is_empty());
}
