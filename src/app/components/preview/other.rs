/*
 * Copyright (c) 2024 Paul Sobolik
 * Created 2024-04-02
 */
use std::io::Error;
use std::path::PathBuf;

use ratatui::layout::Rect;
use ratatui::prelude::Style;
use ratatui::Frame;

use super::message_pane::MessagePane;
use super::preview_pane::PreviewPane;

#[derive(Default)]
pub(super) struct Other {
    // The file's directory entry
    entry: Option<PathBuf>,
    message: String,
    style: Option<Style>,
}

impl MessagePane for Other {
    fn init(&mut self, entry: Option<&PathBuf>, message: &str, style: Option<&Style>) {
        self.entry = entry.cloned();
        self.message = message.to_string();
        self.style = style.cloned();
    }
}

impl PreviewPane for Other {
    fn render(&mut self, area: Rect, frame: &mut Frame<'_>, has_focus: bool) -> Result<(), Error> {
        if let Some(entry) = &self.entry {
            <Self as MessagePane>::render_message(
                entry,
                self.message.as_str(),
                has_focus,
                self.style.unwrap_or_default(),
                frame,
                area,
            )?;
        }
        Ok(())
    }
}
