use std::collections::VecDeque;

use crate::beet::Beet;
use crate::edit::Edit;

const MAX_HISTORY: usize = 200;

struct Entry {
    label: String,
    edit: Edit,
}

#[derive(Default)]
pub struct History {
    undo: VecDeque<Entry>,
    redo: VecDeque<Entry>,
}

impl History {
    /// `inverse` reverts whatever `label` describes.
    pub fn record(&mut self, label: impl Into<String>, inverse: Edit) {
        self.redo.clear();
        self.undo.push_back(Entry {
            label: label.into(),
            edit: inverse,
        });
        if self.undo.len() > MAX_HISTORY {
            self.undo.pop_front();
        }
    }

    /// Drops the redo branch without recording anything (merged property edits).
    pub fn invalidate_redo(&mut self) {
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.back().map(|e| e.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.back().map(|e| e.label.as_str())
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// Returns the label of what was undone.
    pub fn undo(&mut self, beet: &mut Beet) -> Option<String> {
        Self::step(&mut self.undo, &mut self.redo, beet)
    }

    /// Returns the label of what was redone.
    pub fn redo(&mut self, beet: &mut Beet) -> Option<String> {
        Self::step(&mut self.redo, &mut self.undo, beet)
    }

    fn step(
        from: &mut VecDeque<Entry>,
        to: &mut VecDeque<Entry>,
        beet: &mut Beet,
    ) -> Option<String> {
        let entry = from.pop_back()?;
        let inverse = beet.apply(entry.edit)?;
        to.push_back(Entry {
            label: entry.label.clone(),
            edit: inverse,
        });
        Some(entry.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::today;
    #[test]
    fn undo_redo_roundtrip() {
        use egui::{Pos2, Vec2};

        use crate::plant::Plant;
        use crate::species::Species;
        let mut beet = Beet::new(Pos2::ZERO, Vec2::new(1000., 1000.));
        let mut hist = History::default();

        let id = beet.alloc_id();
        let inverse = beet
            .apply(Edit::Insert(
                id,
                Plant::new(Species::Lettuce, Pos2::new(10., 10.), 5., today()),
            ))
            .unwrap();
        hist.record("Test edit", inverse);
        assert_eq!(beet.plants().len(), 1);

        assert!(hist.undo(&mut beet).is_some());
        assert!(beet.plants().is_empty());

        assert!(hist.redo(&mut beet).is_some());
        assert!(beet.plants().contains_key(&id)); // same id comes back
    }

    #[test]
    fn insert_over_existing_is_undoable() {
        use egui::{Pos2, Vec2};

        use crate::plant::Plant;
        use crate::species::Species;
        let mut beet = Beet::new(Pos2::ZERO, Vec2::splat(1000.));
        let id = beet.add_plant(Plant::new(Species::Lettuce, Pos2::new(1., 0.), 5., today()));
        let inv = beet
            .apply(Edit::Insert(
                id,
                Plant::new(Species::Lettuce, Pos2::new(2., 0.), 5., today()),
            ))
            .unwrap();
        let _ = beet.apply(inv);
        assert_eq!(beet.plants()[&id].pos().x, 1.);
    }

    #[test]
    fn move_batch_undoes_to_original_positions() {
        use egui::{Pos2, Vec2, vec2};

        use crate::plant::Plant;
        use crate::species::Species;
        let mut beet = Beet::new(Pos2::ZERO, Vec2::splat(1000.));
        let a = beet.add_plant(Plant::new(
            Species::Lettuce,
            Pos2::new(10., 10.),
            5.,
            today(),
        ));
        let b = beet.add_plant(Plant::new(
            Species::Romaine,
            Pos2::new(20., 20.),
            5.,
            today(),
        ));
        let mut hist = History::default();

        let edit = Edit::Batch(vec![
            Edit::Insert(a, beet.plants()[&a].moved_by(vec2(5., 0.))),
            Edit::Insert(b, beet.plants()[&b].moved_by(vec2(5., 0.))),
        ]);
        hist.record("Test edit", beet.apply(edit).unwrap());
        assert!((beet.plants()[&a].pos().x - 15.).abs() < 1e-3);

        assert!(hist.undo(&mut beet).is_some());
        assert!((beet.plants()[&a].pos().x - 10.).abs() < 1e-3);
        assert!((beet.plants()[&b].pos().x - 20.).abs() < 1e-3);

        assert!(hist.redo(&mut beet).is_some());
        assert!((beet.plants()[&b].pos().x - 25.).abs() < 1e-3);
    }
}
