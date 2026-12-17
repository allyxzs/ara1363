//! Deterministic SVG chart: demo match scores as corn-yellow bars.
use crate::nucleo::{explore, demo_pantry};

pub fn chart_svg() -> String {
    let s = explore(&demo_pantry()).unwrap();
    let (w, row) = (860usize, 46usize);
    let h = 110 + s.matches.len() * row;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"{}\" height=\"{}\" fill=\"#171106\"/>\n<text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#fff8e6\">ARA 1363 — match score (cassava · shrimp · rice)</text>\n",
        w, h, w, h, w, h);
    for (i, m) in s.matches.iter().enumerate() {
        let y = 84 + i * row;
        let bw = (m.score / 100.0 * 430.0).round() as usize;
        out += &format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#e8d5a8\">{} ({})</text>\n<rect x=\"330\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#f5c542\"/>\n<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"bold\" fill=\"#fff8e6\">{:.1}</text>\n",
            y + 17, m.dish, m.region, y, bw, 342 + bw, y + 17, m.score);
    }
    out += "</svg>\n";
    out
}
