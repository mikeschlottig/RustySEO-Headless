//! Renders the External Links tab by delegating to the external links table with the title "External Links".
//! Entry point `render(frame, app, area)`; table logic lives in `ui::components::external_links_table`.

use ratatui::{Frame, layout::Rect};

use crate::models::App;
use crate::ui::components::external_links_table::render_external_links_table;

pub fn render(f: &mut Frame, app: &mut App, area: Rect) {
    render_external_links_table(f, app, area, "External Links");
}
