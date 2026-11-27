use crate::beet::Beet;
use crate::edit::Edit;

const MAX_HISTORY: usize = 200;

#[derive(Default)]
pub struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    pub fn record(&mut self, inverse: Edit) {
        // invalidate redo branch
        self.redo.clear();
        self.undo.push(inverse);
        if self.undo.len() > MAX_HISTORY {
            self.undo.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    pub fn undo(&mut self, beet: &mut Beet) -> bool {
        Self::step(&mut self.undo, &mut self.redo, beet)
    }

    pub fn redo(&mut self, beet: &mut Beet) -> bool {
        Self::step(&mut self.redo, &mut self.undo, beet)
    }

    fn step(from: &mut Vec<Edit>, to: &mut Vec<Edit>, beet: &mut Beet) -> bool {
        let Some(edit) = from.pop() else { return false };
        if let Some(inverse) = beet.apply(edit) {
            to.push(inverse);
        }
        true
    }
}
