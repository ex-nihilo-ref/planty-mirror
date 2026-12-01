use egui::{Pos2, Rect, Vec2};
use planty_protocol::PlantId;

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
            .filter_map(|id| self.beet.plants().get(id).copied())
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

    /// One edit per plant in `ids`: the plant is replaced by `change(plant)`.
    pub(crate) fn changes(&self, ids: &[PlantId], change: impl Fn(&Plant) -> Plant) -> Vec<Edit> {
        ids.iter()
            .filter_map(|id| {
                self.beet
                    .plants()
                    .get(id)
                    .map(|p| Edit::Insert(*id, change(p)))
            })
            .collect()
    }

    /// Replaces plants in one undo step, labelled "<verb> <n plants>".
    pub(crate) fn commit_changes(
        &mut self,
        verb: &str,
        ids: &[PlantId],
        change: impl Fn(&Plant) -> Plant,
    ) {
        let edits = self.changes(ids, change);
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("{verb} {}", n_plants(n)), Edit::Batch(edits));
        }
    }

    /// The same for the selection.
    pub(crate) fn commit_selected(&mut self, verb: &str, change: impl Fn(&Plant) -> Plant) {
        let ids = self.selected.clone();
        self.commit_changes(verb, &ids, change);
    }

    pub(crate) fn commit_move(&mut self, delta: Vec2) {
        if delta != Vec2::ZERO {
            self.commit_selected("Moved", |p| p.moved_by(delta));
        }
    }

    pub(crate) fn delete_plants(&mut self, ids: &[PlantId]) {
        let label = match ids {
            [id] => self.beet.plants().get(id).map_or_else(
                || "Deleted plant".to_owned(),
                |p| format!("Deleted {} #{id}", p.name()),
            ),
            _ => format!("Deleted {}", n_plants(ids.len())),
        };
        self.remove_with_label(label, ids);
    }

    pub(crate) fn remove_plants(&mut self, verb: &str, ids: &[PlantId]) {
        self.remove_with_label(format!("{verb} {}", n_plants(ids.len())), ids);
    }

    fn remove_with_label(&mut self, label: String, ids: &[PlantId]) {
        if ids.is_empty() {
            return;
        }
        let edits = ids.iter().map(|id| Edit::Remove(*id)).collect();
        self.commit(label, Edit::Batch(edits));
    }

    pub(crate) fn delete_selected(&mut self) {
        let ids = self.selected.clone();
        self.delete_plants(&ids);
    }

    /// Selects `id`. With `extend` it is toggled in the selection instead of replacing it.
    pub(crate) fn select_plant(&mut self, id: PlantId, extend: bool) {
        if !extend {
            self.selected.clear();
        }
        if let Some(i) = self.selected.iter().position(|s| *s == id) {
            self.selected.remove(i);
        } else {
            self.selected.push(id);
        }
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
