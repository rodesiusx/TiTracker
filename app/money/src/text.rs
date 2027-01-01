//! Amounts as people type and read them.
use crate::Cents;

/// "12,5", "12.50", "1,240", "1 240" and Arabic digits. `None` when it is not an amount.
pub fn parse_amount(text: &str) -> Option<Cents> {
    let s: String = text.trim().chars().filter(|c| !c.is_whitespace() && *c != '٬').map(|c| match c {
        '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
        '٫' => '.',
        c => c,
    }).collect();
    // A comma with exactly three digits after it separates thousands.
    let grouped = {
        let whole = s.split('.').next().unwrap_or("");
        let mut parts = whole.split(',');
        let head = parts.next().unwrap_or("");
        let tail: Vec<_> = parts.collect();
        !tail.is_empty() && (1..=3).contains(&head.len()) && tail.iter().all(|p| p.len() == 3)
    };
    let s = if grouped { s.replace(',', "") } else { s.replacen(',', ".", 1) };
    let (whole, part) = s.split_once('.').unwrap_or((&s, ""));
    let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || whole.len() > 10 || part.len() > 2 || !digits(whole) || !digits(part) {
        return None;
    }
    Some(whole.parse::<Cents>().ok()? * 100 + format!("{part:0<2}").parse::<Cents>().ok()?)
}

fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// For rows: centimes only when there are some.
pub fn money(c: Cents) -> String {
    let (sign, a) = (if c < 0 { "-" } else { "" }, c.unsigned_abs());
    match a % 100 {
        0 => format!("{sign}{}", group(a / 100)),
        r => format!("{sign}{}.{r:02}", group(a / 100)),
    }
}

/// For big numbers: rounded down, never more than there is.
pub fn whole(c: Cents) -> String {
    let n = c.div_euclid(100);
    format!("{}{}", if n < 0 { "-" } else { "" }, group(n.unsigned_abs()))
}

/// For what is missing: rounded up, never less than it is.
pub fn missing(c: Cents) -> String {
    group((c.max(0) as u64).div_ceil(100))
}
