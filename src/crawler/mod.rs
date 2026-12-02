//! Crawler module root: re-exports `CrawlEngine` and `PageData` and defines the `CrawlMessage` enum.
//! `CrawlMessage`: `Page(PageData)` or `Progress { scanned, queued, processing }`, sent to the UI.

pub mod engine;
pub mod export;
pub mod external_check;
pub mod fetching;
pub mod helpers;
pub mod queue;
pub mod sitemap;
pub mod stats;
pub mod url_normalizer;

pub use engine::CrawlEngine;
pub use helpers::html_parser::PageData;

#[derive(Clone)]
pub enum CrawlMessage {
    Page(PageData),
    Progress {
        scanned: usize,
        queued: usize,
        processing: usize,
    },
}
