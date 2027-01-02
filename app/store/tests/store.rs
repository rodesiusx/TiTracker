use money::saved::{Row, Saved, changes};
use money::*;
use store::Store;

fn file(name: &str) -> std::path::PathBuf {
    let f = std::env::temp_dir().join(format!("ttracker-{}-{name}.db", std::process::id()));
    let _ = std::fs::remove_file(&f);
    f
}
fn write(s: &mut Store, kept: &mut Vec<Row>, next: &Saved) -> usize {
    let (rows, n) = (next.rows(), s.changes().unwrap());
    s.save(&changes(kept, &rows)).unwrap();
    *kept = rows;
    (s.changes().unwrap() - n) as usize
}

#[test]
fn everything_comes_back() {
    let f = file("all");
    let mut s = Store::open(&f).unwrap();
    let (mut kept, mut x) = (s.load().unwrap(), Saved::from_rows(s.load().unwrap()).unwrap());
    assert_eq!(x, Saved::default());
    write(&mut s, &mut kept, &x);

    let day = Day::new(2027, 1, 31);
    let b = &mut x.book;
    b.start_day = 15;
    b.accounts.push(Account { id: "a".into(), name: "Savings".into(), usage: Use::Save, opening: 5, archived: true });
    b.entries.push(Entry { id: "1".into(), category: Some("food".into()), note: "x'); DROP TABLE item; --".into(), ..Entry::new(Kind::Expense, 1_250, day, "cash", "قهوة 2 مع Sara 15") });
    b.entries.push(Entry { id: "2".into(), ..Entry::new(Kind::Expense, 100, day, "cash", "B") });
    b.rules.push(Rule { id: "r".into(), income: false, name: "Gym".into(), amount: 15_000, account: "cash".into(), category: None, unit: Some(Unit::Month), every: 1, start: day, end: None, counts: false, made_on: day , reminder: None });
    b.answers.push(Answer { occurrence: format!("r:{day}"), on: day, added: false });
    b.people.push(Person { id: "p".into(), name: "Sara".into(), due: Some(day) });
    b.write_offs.push(WriteOff { person: "p".into(), date: day, amount: 7 });
    b.goals.push(Goal { id: "g".into(), name: "Laptop".into(), target: 9, date: None, account: "a".into() });
    b.budgets.push(Budget { category: "food".into(), amount: 3 });
    b.rates = vec![Rate { from: day, save: 10, invest: 5 }];
    x.settings.features = vec!["saving".into()];
    x.device.agreed = Some(day);
    write(&mut s, &mut kept, &x);
    drop(s);
    let mut s = Store::open(&f).unwrap();
    assert_eq!(Saved::from_rows(s.load().unwrap()).unwrap(), x);

    // One change writes one row.
    let before = x.clone();
    x.book.entries[1].amount = 200;
    assert_eq!(write(&mut s, &mut kept, &x), 1);
    // A deleted entry that is undone goes back to its place.
    x.book.entries.remove(0);
    assert_eq!(write(&mut s, &mut kept, &x), 1);
    assert_eq!(Saved::from_rows(s.load().unwrap()).unwrap(), x);
    assert_eq!(write(&mut s, &mut kept, &before), 2);
    assert_eq!(Saved::from_rows(s.load().unwrap()).unwrap(), before);
    drop(s);
    std::fs::remove_file(f).unwrap();
}

#[test]
fn a_newer_file_is_left_alone() {
    let f = file("newer");
    drop(Store::open(&f).unwrap());
    rusqlite::Connection::open(&f).unwrap().pragma_update(None, "user_version", 99).unwrap();
    assert!(Store::open(&f).is_err());
    std::fs::remove_file(f).unwrap();
}
