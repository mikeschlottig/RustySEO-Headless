//! clap argument struct `Cli` for `rustyseo`: crawl URL, mode, depth, page cap, concurrency, JS and output.
//! Flags left unset fall back to `cli-settings.toml`, per the field doc comments.
//! `--format` accepts only "json" (per its doc comment); `--js` switches the crawl to headless Chrome.

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "rustyseo", about = "Terminal-based SEO analysis tool")]
pub struct Cli {
    /// Start URL to crawl. Empty launches the interactive TUI.
    #[arg(short, long, default_value = "")]
    pub url: String,

    /// Crawl mode: quick (start page only) or site (BFS crawl).
    /// Defaults to the mode in cli-settings.toml.
    #[arg(long)]
    pub mode: Option<String>,

    /// Max link-hop depth from the start URL in site mode.
    /// 0 = unlimited (max_pages still bounds). Defaults to cli-settings.toml.
    #[arg(long)]
    pub depth: Option<usize>,

    /// Cap on successfully crawled pages. Defaults to cli-settings.toml.
    #[arg(long)]
    pub max_pages: Option<usize>,

    /// Concurrent in-flight requests. Defaults to cli-settings.toml.
    #[arg(long)]
    pub concurrency: Option<usize>,

    /// Render pages with headless Chrome instead of static fetch.
    #[arg(long, default_value_t = false)]
    pub js: bool,

    /// Output format for headless crawls. Only "json" is supported.
    #[arg(long, default_value = "json")]
    pub format: String,

    /// Write headless output here instead of stdout.
    #[arg(short, long)]
    pub output: Option<PathBuf>,
}
