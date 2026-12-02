//! Crawl lifecycle on `App`: starts crawls, toggles crawl mode and depth, reloads settings, runs link checks.
//! `start_crawl` clears tables and counters, runs `spawn_robots_analysis`, then spawns a task running `CrawlEngine`.
//! `cycle_crawl_mode` and `nudge_depth_limit` change `settings` and call `settings.save()`; depth is capped at 10,000.
//! `start_external_link_check` dedups external destinations for `crawler::external_check`; user agent defaults to RustySEO/0.1.0.

use crate::crawler::CrawlEngine;
use crate::models::{App, AppSettings};

impl App {
    pub fn open_settings_file(&mut self) {
        let path = crate::models::AppSettings::path();

        // Use runtime OS detection for more reliability
        let cmd = match std::env::consts::OS {
            "macos" => "open",
            "windows" => "start",
            _ => "xdg-open",
        };

        let _ = std::process::Command::new(cmd).arg(path).spawn();

        self.log("Opening settings file...".to_string());
    }

    pub fn start_crawl(&mut self) {
        if self.input_url.is_empty() {
            return;
        }

        self.is_crawling = true;
        self.crawl_progress = 0.0;
        self.table_data.clear();
        self.page_summaries.clear();
        self.css_counts.clear();
        self.js_counts.clear();
        self.image_counts.clear();
        self.seen_files.clear();
        self.seen_css.clear();
        self.seen_js.clear();
        self.seen_images.clear();
        self.internal_table_data.clear();
        self.external_table_data.clear();
        self.redirects_table_data.clear();
        self.css_urls_table_data.clear();
        self.js_urls_table_data.clear();
        self.extractor_table_data.clear();
        self.images_table_data.clear();
        self.files_table_data.clear();
        self.url_to_status.clear();
        self.redirect_map.clear();
        self.canonical_map.clear();
        self.link_scores.clear();
        self.current_page = 0;
        self.internal_current_page = 0;
        self.external_current_page = 0;
        self.redirects_current_page = 0;
        self.css_urls_current_page = 0;
        self.js_urls_current_page = 0;
        self.content_current_page = 0;
        self.extractor_current_page = 0;
        self.images_current_page = 0;
        self.files_current_page = 0;

        self.apply_filter();
        self.apply_internal_filter();
        self.apply_external_filter();
        self.apply_redirects_filter();
        self.apply_css_urls_filter();
        self.apply_js_urls_filter();
        self.apply_extractor_filter();
        self.apply_content_filter();
        self.apply_images_filter();
        self.apply_files_filter();

        let url = self.input_url.clone();
        let (tx, rx) = tokio::sync::mpsc::channel(1000);
        self.crawl_receiver = Some(rx);

        self.log(format!("Starting crawl for: {}", url));

        // Spawn robots analysis in background
        self.spawn_robots_analysis(&url);

        let settings = self.settings.clone().unwrap_or_else(|| AppSettings::load());

        tokio::spawn(async move {
            let crawler = CrawlEngine::new()
                .await
                .with_max_pages(settings.crawler.max_pages)
                .with_concurrency(settings.crawler.concurrency)
                .with_javascript(settings.crawler.enable_javascript)
                .with_crawl_mode(settings.crawler.crawl_mode, settings.crawler.depth_limit)
                .with_pagespeed(Some(settings.connectors.pagespeed));

            crawler.crawl_concurrently(&url, tx).await;
        });
    }

    /// Cycle Quick <-> Site crawl mode from the TUI settings tab.
    /// Persists to cli-settings.toml so the next crawl (and --mode default) uses it.
    pub fn cycle_crawl_mode(&mut self) {
        let outcome = if let Some(settings) = self.settings.as_mut() {
            settings.crawler.crawl_mode = settings.crawler.crawl_mode.toggled();
            let label = settings.crawler.crawl_mode.label();
            match settings.save() {
                Ok(()) => format!("Crawl mode: {label}"),
                Err(e) => format!("Failed to save settings: {e}"),
            }
        } else {
            "No settings loaded".to_string()
        };
        self.log(outcome);
    }

    /// Nudge the Site-mode depth limit (0 = unlimited). Persists to disk.
    pub fn nudge_depth_limit(&mut self, delta: isize) {
        let outcome = if let Some(settings) = self.settings.as_mut() {
            let next = settings.crawler.depth_limit.saturating_add_signed(delta);
            settings.crawler.depth_limit = next.min(10_000);
            match settings.save() {
                Ok(()) => format!(
                    "Depth limit: {}",
                    if next == 0 {
                        "unlimited".to_string()
                    } else {
                        next.to_string()
                    }
                ),
                Err(e) => format!("Failed to save settings: {e}"),
            }
        } else {
            "No settings loaded".to_string()
        };
        self.log(outcome);
    }

    pub fn reload_settings_if_changed(&mut self) {
        let mut changed = false;
        if let Some(ref rx) = self.settings_receiver {
            while let Ok(_) = rx.try_recv() {
                changed = true;
            }
        }

        if changed || self.check_settings_mtime() {
            self.settings = Some(AppSettings::load());
            self.log("Settings reloaded".to_string());
        }
    }

    /// Kicks off status checks for every unique external destination URL found
    /// during the crawl. Opt-in via settings.crawler.check_external_links -
    /// most crawls don't need off-site links verified, and it adds one request
    /// per unique external URL.
    pub fn start_external_link_check(&mut self) {
        use std::collections::HashSet;

        let unique_urls: Vec<String> = self
            .external_table_data
            .iter()
            .map(|link| link.destination.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        if unique_urls.is_empty() {
            return;
        }

        let user_agent = self
            .settings
            .as_ref()
            .map(|s| s.crawler.user_agent.clone())
            .unwrap_or_else(|| "RustySEO/0.1.0".to_string());

        self.log(format!(
            "SYSTEM - Checking {} external link(s)...",
            unique_urls.len()
        ));

        self.external_status_receiver = Some(
            crate::crawler::external_check::spawn_external_link_check(unique_urls, user_agent),
        );
    }

    pub fn check_settings_mtime(&mut self) -> bool {
        let path = AppSettings::path();
        if let Ok(metadata) = std::fs::metadata(path) {
            if let Ok(mtime) = metadata.modified() {
                if let Some(last_mtime) = self.last_settings_mtime {
                    if mtime > last_mtime {
                        self.last_settings_mtime = Some(mtime);
                        return true;
                    }
                } else {
                    self.last_settings_mtime = Some(mtime);
                    return false;
                }
            }
        }
        false
    }
}
