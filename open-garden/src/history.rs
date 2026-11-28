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

    pub fn invalidate_redo(&mut self) {
        self.redo.clear();
    }

    fn step(from: &mut Vec<Edit>, to: &mut Vec<Edit>, beet: &mut Beet) -> bool {
        let Some(edit) = from.pop() else { return false };
        if let Some(inverse) = beet.apply(edit) {
            to.push(inverse);
            true
        } else {
            false
        }
    }
}

#[test]
fn undo_redo_roundtrip() {
    use crate::plant::Plant;
    use crate::species::Species;
    use egui::{Pos2, Vec2};
    let mut beet = Beet::new(Pos2::ZERO, Vec2::new(1000., 1000.));
    let mut hist = History::default();

    let id = beet.alloc_id();
    let inverse = beet
        .apply(Edit::Insert(
            id,
            Plant::new(Species::Lettuce, Pos2::new(10., 10.), 5.),
        ))
        .unwrap();
    hist.record(inverse);
    assert_eq!(beet.plants.len(), 1);

    assert!(hist.undo(&mut beet));
    assert!(beet.plants.is_empty());

    assert!(hist.redo(&mut beet));
    assert!(beet.plants.contains_key(&id)); // same id comes back
}

#[test]
fn insert_over_existing_is_undoable() {
    use crate::plant::Plant;
    use crate::species::Species;
    use egui::{Pos2, Vec2};
    let mut beet = Beet::new(Pos2::ZERO, Vec2::splat(1000.));
    let id = beet.add_plant(Plant::new(Species::Lettuce, Pos2::new(1., 0.), 5.));
    let inv = beet
        .apply(Edit::Insert(
            id,
            Plant::new(Species::Lettuce, Pos2::new(2., 0.), 5.),
        ))
        .unwrap();
    let _ = beet.apply(inv);
    assert_eq!(beet.plants[&id].pos().x, 1.);
}

#[test]
fn move_batch_undoes_to_original_positions() {
    use crate::plant::Plant;
    use crate::species::Species;
    use egui::{Pos2, Vec2, vec2};
    let mut beet = Beet::new(Pos2::ZERO, Vec2::splat(1000.));
    let a = beet.add_plant(Plant::new(Species::Lettuce, Pos2::new(10., 10.), 5.));
    let b = beet.add_plant(Plant::new(Species::Romaine, Pos2::new(20., 20.), 5.));
    let mut hist = History::default();

    let edit = Edit::Batch(vec![
        Edit::Insert(a, beet.plants[&a].moved_by(vec2(5., 0.))),
        Edit::Insert(b, beet.plants[&b].moved_by(vec2(5., 0.))),
    ]);
    hist.record(beet.apply(edit).unwrap());
    assert!((beet.plants[&a].pos().x - 15.).abs() < 1e-3);

    assert!(hist.undo(&mut beet));
    assert!((beet.plants[&a].pos().x - 10.).abs() < 1e-3);
    assert!((beet.plants[&b].pos().x - 20.).abs() < 1e-3);

    assert!(hist.redo(&mut beet));
    assert!((beet.plants[&b].pos().x - 25.).abs() < 1e-3);
}
