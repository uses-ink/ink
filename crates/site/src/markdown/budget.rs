/// How many bytes of one kind may still be drawn in a file.
pub struct Budget {
    left: usize,
    spent: bool,
}

impl Budget {
    pub const fn new(bytes: usize) -> Self {
        Self { left: bytes, spent: false }
    }

    /// Takes `bytes`.
    ///
    /// # Errors
    /// When fewer are left: whether it is the first time, which is when the writer is told.
    pub fn spend(&mut self, bytes: usize) -> Result<(), bool> {
        match self.left.checked_sub(bytes) {
            Some(left) => {
                self.left = left;
                Ok(())
            }
            None => Err(!std::mem::replace(&mut self.spent, true)),
        }
    }
}
