//! Where one folder that holds all there is puts it, and how to take that back.

use model::{Path, Route, Slug, Visible};
use russh::Error;
use show::Line;

use super::say::Say;
use crate::ssh::ask::Verb;

impl Say {
    /// Tells one whose folder held nothing, and now holds all in one folder, where that puts it and how to take it back.
    pub(super) async fn wrapped(&self, folder: &Path) -> Result<(), Error> {
        // One that no address can be made of has nothing to be told of.
        let Ok(slugs) = Slug::all(folder) else { return Ok(()) };
        let at = Route::page(&slugs);
        let lines = [
            Line::from(format!(
                "everything is in {}/, so its address begins with {at}.",
                Visible::line(folder.as_str())
            )),
            Line::from("to have it at the top: ").then(self.typed(Verb::Undo, &[])),
            Line::from("then send it again with /. after the folder's name"),
        ];
        let screen = self.screen();
        self.aside(&lines.map(|line| line.draw(&screen) + "\n").concat()).await
    }
}
