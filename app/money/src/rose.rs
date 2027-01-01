//! The rose: one petal per day, drawn by `kept`.

pub struct Line {
    /// 0 inside, 1 outside. Chooses the colour.
    pub p: f64,
    pub points: Vec<(f64, f64)>,
}

/// Points from `first` to `last` are coloured, the others are grey.
pub struct Rose {
    pub first: usize,
    pub last: usize,
    pub lines: Vec<Line>,
}

/// Same curve as the function in the brief, in a square from -1 to 1. One difference: the colour
/// starts at the first recorded day, so starting on the 10th leaves days 1 to 9 grey.
pub fn rose(kept: &[Option<f64>], month: u32, lines: usize, steps: usize) -> Rose {
    use std::f64::consts::TAU;
    let n = kept.len();
    let at = |days: usize| (days as f64 / n as f64 * steps as f64).round() as usize;
    let (first, last) = match (kept.iter().position(Option::is_some), kept.iter().rposition(Option::is_some)) {
        (Some(a), Some(b)) => (at(a), at(b + 1)),
        _ => (0, 0),
    };
    let val = |i: i64| kept[i.rem_euclid(n as i64) as usize].unwrap_or(0.5).clamp(-0.5, 1.0);
    let lobes = (5 + month % 7) as f64;
    // (angle, how open the petal is) for every step, shared by all lines
    let ring: Vec<(f64, f64)> = (0..=steps).map(|q| {
        let t = q as f64 / steps as f64 * TAU;
        let u = t / TAU * n as f64 - 0.5;
        let (i, w) = (u.floor(), u - u.floor());
        let s = w * w * (3.0 - 2.0 * w);
        (t, val(i as i64) * (1.0 - s) + val(i as i64 + 1) * s)
    }).collect();
    let lines = (0..lines).map(|j| {
        let p = j as f64 / (lines - 1) as f64;
        let points = ring.iter().map(|&(t, open)| {
            let r = 0.50 + 0.31 * p + (0.06 + 0.055 * p) * open * (n as f64 * t + p * TAU).sin()
                + 0.065 * (lobes * t + p * TAU).cos() * (0.35 + 0.65 * p);
            (r * t.sin(), -r * t.cos())
        }).collect();
        Line { p, points }
    }).collect();
    Rose { first, last, lines }
}
