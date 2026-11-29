use egui::{Pos2, Rect, Vec2};

use crate::{
    OpenGarden, activity::n_plants, app::properties::PropField, edit::Edit, grid::grid_points,
    plant::Plant, ruler, species::Species,
};

impl OpenGarden {
    pub(crate) fn commit(&mut self, label: impl Into<String>, edit: Edit) {
        self.open_prop = None;
        if let Some(inverse) = self.beet.apply(edit) {
            let label = label.into();
            self.log.push(label.clone());
            self.history.record(label, inverse);
            self.after_edit();
        }
    }

    pub(crate) fn undo(&mut self) {
        self.open_prop = None;
        if let Some(label) = self.history.undo(&mut self.beet) {
            self.log.push(format!("Undo: {label}"));
            self.after_edit();
        }
    }

    pub(crate) fn redo(&mut self) {
        self.open_prop = None;
        if let Some(label) = self.history.redo(&mut self.beet) {
            self.log.push(format!("Redo: {label}"));
            self.after_edit();
        }
    }

    pub(crate) fn commit_prop(&mut self, field: PropField, label: String, edits: Vec<Edit>) {
        let merge = self.open_prop == Some(field);
        if let Some(inverse) = self.beet.apply(Edit::Batch(edits)) {
            if merge {
                self.history.invalidate_redo();
            } else {
                self.log.push(label.clone());
                self.history.record(label, inverse);
            }
            self.open_prop = Some(field);
            self.after_edit();
        }
    }

    fn after_edit(&mut self) {
        let plants = &self.beet.plants();
        self.selected.retain(|id| plants.contains_key(id));
        self.robot.clear();
    }

    pub(crate) fn delete_selected(&mut self) {
        let edits: Vec<Edit> = self.selected.iter().map(|id| Edit::Remove(*id)).collect();
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("Deleted {}", n_plants(n)), Edit::Batch(edits));
        }
    }

    /// Where plants would go for `area` (clipped to the bed). `None` = too many.
    pub(crate) fn grid_positions(&self, area: Rect) -> Option<Vec<Pos2>> {
        let area = area.intersect(self.beet.bounds());
        let radius = self.brush.radius;
        let mut points = grid_points(area, self.grid.spacing, radius, self.grid.stagger)?;
        if self.grid.skip_occupied {
            points.retain(|p| {
                !self
                    .beet
                    .plants()
                    .values()
                    .any(|o| o.pos().distance(*p) < o.size() + radius)
            });
        }
        Some(points)
    }

    pub(crate) fn commit_grid(&mut self, area: Rect) {
        let Some(points) = self.grid_positions(area) else {
            return;
        };
        if points.is_empty() {
            return;
        }
        let (species, radius) = (self.brush.species, self.brush.radius);
        let mut edits = Vec::with_capacity(points.len());
        let mut ids = Vec::with_capacity(points.len());
        for pos in points {
            let id = self.beet.alloc_id();
            ids.push(id);
            edits.push(Edit::Insert(
                id,
                Plant::new(species, pos, radius, self.date),
            ));
        }
        let n = edits.len();
        self.commit(format!("Grid: {n} {}", species.name()), Edit::Batch(edits));
        self.selected = ids; // in snake order, so "Generate Path" gives a sensible route
    }

    pub(crate) fn commit_move(&mut self, delta: Vec2) {
        if delta == Vec2::ZERO {
            return;
        }
        let edits: Vec<Edit> = self
            .selected
            .iter()
            .filter_map(|id| {
                self.beet
                    .plants()
                    .get(id)
                    .map(|p| Edit::Insert(*id, p.moved_by(delta)))
            })
            .collect();
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("Moved {}", n_plants(n)), Edit::Batch(edits));
        }
    }

    pub(crate) fn place_plant(&mut self, species: Species, radius: f32, pos: Pos2) {
        if !self.beet.bounds().contains(pos) {
            return;
        }
        let id = self.beet.alloc_id();
        self.commit(
            format!("Planted {}", species.name()),
            Edit::Insert(id, Plant::new(species, pos, radius, self.date)),
        );
        self.selected = vec![id];
    }

    pub(crate) fn selected_plants(&self) -> Vec<Plant> {
        self.selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id).cloned())
            .collect()
    }

    pub(crate) fn clamp_delta(&self, delta: Vec2) -> Vec2 {
        let positions = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id))
            .map(Plant::pos);
        clamp_shift(self.beet.bounds(), positions, delta)
    }

    /// Applies grid snapping if it is switched on.
    pub(crate) fn snapped(&self, pos: Pos2) -> Pos2 {
        if self.snap {
            ruler::snap(pos, self.beet.origin(), ruler::grid_step(&self.camera))
        } else {
            pos
        }
    }

    /// Snaps a drag so that the grabbed plant lands on the grid and the others keep their offset.
    pub(crate) fn snapped_delta(&self, anchor: Pos2, delta: Vec2) -> Vec2 {
        let reference = self
            .plant_at(anchor)
            .or_else(|| self.selected.first().copied())
            .and_then(|id| self.beet.plants().get(&id));
        let Some(plant) = reference else {
            return delta;
        };
        self.snapped(plant.pos() + delta) - plant.pos()
    }
}

pub(crate) fn clamp_shift(bed: Rect, positions: impl Iterator<Item = Pos2>, delta: Vec2) -> Vec2 {
    let (mut lo, mut hi) = (Vec2::splat(f32::NEG_INFINITY), Vec2::splat(f32::INFINITY));
    for pos in positions {
        lo = lo.max(bed.min - pos);
        hi = hi.min(bed.max - pos);
    }
    delta.max(lo).min(hi)
}
