use model::Gate;

use super::Layout;
use crate::error::Error;
use crate::kept::Kept;

impl Layout {
    fn gate_file(&self) -> Kept<Gate> {
        Kept::at(self.root.join("gate.json"))
    }

    /// Keeps how writers reach the server that runs on these folders, for the commands of its host.
    ///
    /// # Errors
    /// When it cannot be written.
    pub fn publish_gate(&self, gate: &Gate) -> exn::Result<(), Error> {
        self.gate_file().replace(gate)
    }

    /// How writers reach the server that last ran here; `None` when none did.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn gate(&self) -> exn::Result<Option<Gate>, Error> {
        self.gate_file().read()
    }
}
