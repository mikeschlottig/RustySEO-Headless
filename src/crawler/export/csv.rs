//! CSV export entry point for the overview tab; currently only prints a status line and rejects other tabs.
//! `export_data(tab)` prints a status line for "overview" and returns `Err` for any other tab.
//! Writes no CSV file.

use crate::tui_println;

pub fn export_data(tab: &str) -> Result<(), String> {
    match tab {
        "overview" => tui_println!("Exporting Overview Data to CSV"),
        _ => return Err(format!("Unsupported tab: {}", tab)),
    }
    Ok(())
}
