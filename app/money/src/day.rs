//! Plain calendar days, without time or time zone.
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::fmt;

/// Days since 1 January 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(pub i32);

impl Day {
    /// `month` is 1 to 12. The day is not checked, see [`Day::parse`].
    pub fn new(year: i32, month: u32, day: u32) -> Day {
        // Howard Hinnant, "days from civil"
        let y = if month <= 2 { year - 1 } else { year };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let mp = (month as i32 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + day as i32 - 1;
        Day(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
    }

    /// Year, month (1 to 12), day.
    pub fn ymd(self) -> (i32, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (yoe + era * 400 + i32::from(m <= 2), m as u32, d as u32)
    }

    /// Reads "YYYY-MM-DD" and refuses days that do not exist.
    pub fn parse(s: &str) -> Option<Day> {
        let mut p = s.split('-');
        let (y, m, d) = (p.next()?, p.next()?, p.next()?);
        if p.next().is_some() || y.len() != 4 || m.len() != 2 || d.len() != 2 {
            return None;
        }
        let (y, m, d) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
        if !(1..=12).contains(&m) {
            return None;
        }
        let day = Day::new(y, m, d);
        (day.ymd() == (y, m, d)).then_some(day)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, days: i32) -> Day {
        Day(self.0 + days)
    }

    /// 0 is Sunday.
    pub fn weekday(self) -> usize {
        (self.0 + 4).rem_euclid(7) as usize
    }

    /// The same day `k` months later. 31 January gives 28 February, then 31 March.
    pub fn months_later(self, k: i32) -> Day {
        let (y, m, d) = self.ymd();
        let (y, m) = month_add(y, m, k);
        let (ny, nm) = month_add(y, m, 1);
        let last = Day::new(ny, nm, 1).add(-1).ymd().2;
        Day::new(y, m, d.min(last))
    }

    /// First and last day of the month that holds this day, when months start on `start_day` (1 to 28).
    pub fn period(self, start_day: u32) -> Period {
        let (y, m, d) = self.ymd();
        let (y, m) = month_add(y, m, if d < start_day { -1 } else { 0 });
        let (ny, nm) = month_add(y, m, 1);
        Period { from: Day::new(y, m, start_day), to: Day::new(ny, nm, start_day).add(-1) }
    }
}

fn month_add(year: i32, month: u32, k: i32) -> (i32, u32) {
    let n = year * 12 + month as i32 - 1 + k;
    (n.div_euclid(12), n.rem_euclid(12) as u32 + 1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    pub from: Day,
    pub to: Day,
}

impl Period {
    pub fn days(self) -> impl Iterator<Item = Day> {
        (self.from.0..=self.to.0).map(Day)
    }
    pub fn has(self, day: Day) -> bool {
        self.from <= day && day <= self.to
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (y, m, d) = self.ymd();
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}
impl Serialize for Day {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Day, D::Error> {
        let s = String::deserialize(d)?;
        Day::parse(&s).ok_or_else(|| D::Error::custom(format!("not a day: {s}")))
    }
}
