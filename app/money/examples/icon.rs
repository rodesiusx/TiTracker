//! Draws the app icon, a small rose with 9 thick lines: cargo run -p money --example icon > icon.svg
fn main() {
    let rose = money::rose(&[Some(0.9); 12], 2, 9, 480);
    let stops = [[0x0E, 0x6B, 0x63], [0x3B, 0x3F, 0x9E], [0x8C, 0x3A, 0x86]];
    println!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1.25 -1.25 2.5 2.5" width="1024" height="1024"><rect x="-1.25" y="-1.25" width="2.5" height="2.5" fill="#EEF3EE"/>"##);
    for line in rose.lines {
        let (k, t) = if line.p < 0.5 { (0, line.p * 2.0) } else { (1, line.p * 2.0 - 1.0) };
        let c: Vec<_> = (0..3).map(|i| (stops[k][i] as f64 * (1.0 - t) + stops[k + 1][i] as f64 * t).round().to_string()).collect();
        // Wider apart than in the app, so the lines stay separate when small.
        let points: Vec<_> = line.points.iter().map(|p| { let s = 0.62 + 0.42 * line.p; format!("{:.3},{:.3}", p.0 * s, p.1 * s) }).collect();
        println!(r#"<polygon points="{}" fill="none" stroke="rgb({})" stroke-width="0.034"/>"#, points.join(" "), c.join(","));
    }
    println!("</svg>");
}
