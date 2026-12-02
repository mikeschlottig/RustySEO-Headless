//! Counts whitespace-separated words in an HTML document's text content (`get_words`).
//! Input: `scraper::Html`; output: `usize`; pure, no I/O.

use scraper::Html;

pub fn get_words(html: &Html) -> usize {
    let text = html
        .root_element()
        .text()
        .collect::<String>()
        .replace("\n", " ")
        .replace("\t", " ");

    text.split_whitespace().count()
}
