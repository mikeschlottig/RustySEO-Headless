//! Classifies a parsed HTML document: 0.0 if its total text is under 10 characters, else 1.0.
//! Input: `scraper::Html`; output: `f32`; pure, no I/O.

use scraper::Html;

pub fn classify_content(html: &Html) -> f32 {
    let text = html.root_element().text().collect::<String>();

    if text.len() < 10 { 0.0 } else { 1.0 }
}
