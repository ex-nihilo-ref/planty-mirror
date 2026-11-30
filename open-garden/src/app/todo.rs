use egui::{Ui, Vec2};
use planty_protocol::PlantId;

use super::plant_list::ListAction;
use crate::{
    activity::n_plants,
    app::OpenGarden,
    beet::Beet,
    edit::Edit,
    season::{Lifespan, MONTH_NAMES},
    species::Species,
    time::{self, Date},
    tool::Tool,
};

pub(crate) struct Todo {
    /// Plants in their harvest window, per species in the order of `Species::ALL`
    ready: Vec<Vec<PlantId>>,
    /// Plants whose harvest window is over
    overdue: Vec<PlantId>,
    thirsty: Vec<PlantId>,
}

impl Todo {
    pub(crate) fn new(beet: &Beet, date: Date) -> Self {
        let mut ready = vec![Vec::new(); Species::ALL.len()];
        let (mut overdue, mut thirsty) = (Vec::new(), Vec::new());
        for (id, plant) in beet.plants() {
            if plant.is_overdue(date) {
                overdue.push(*id);
            } else if plant.is_mature(date) {
                ready[plant.species() as usize].push(*id);
            }
            if plant.needs_water(date) {
                thirsty.push(*id);
            }
        }
        Self {
            ready,
            overdue,
            thirsty,
        }
    }

    /// `armed`: the species currently selected for the plant brush, if any.
    pub(crate) fn ui(&self, ui: &mut Ui, date: Date, armed: Option<Species>) -> Option<ListAction> {
        let mut action = None;

        let total: usize = self.ready.iter().map(Vec::len).sum();
        ui.strong(format!("Ready to harvest ({total})"));
        if total == 0 {
            ui.weak("Nothing is ready yet.");
        }
        ui.horizontal_wrapped(|ui| {
            for (species, ids) in Species::ALL.into_iter().zip(&self.ready) {
                if !ids.is_empty()
                    && ui
                        .button(format!("{} ×{}", species.name(), ids.len()))
                        .clicked()
                {
                    action = Some(ListAction::SelectMany(ids.clone()));
                }
            }
        });

        if !self.overdue.is_empty() {
            ui.add_space(6.0);
            ui.strong(format!("Past harvest ({})", self.overdue.len()));
            let button = ui.button(format!("Select all {}", self.overdue.len()));
            if button
                .on_hover_text("The harvest window of these plants is over. Time to clear the bed?")
                .clicked()
            {
                action = Some(ListAction::SelectMany(self.overdue.clone()));
            }
        }

        ui.add_space(6.0);
        ui.strong(format!("Needs water ({})", self.thirsty.len()));
        if self.thirsty.is_empty() {
            ui.weak("All plants are watered.");
        } else if ui
            .button(format!("Select all {}", self.thirsty.len()))
            .clicked()
        {
            action = Some(ListAction::SelectMany(self.thirsty.clone()));
        }

        ui.add_space(6.0);
        let month = time::month(date);
        ui.strong(format!("Sow now ({})", MONTH_NAMES[usize::from(month) - 1]));
        let in_season: Vec<Species> = Species::ALL
            .into_iter()
            .filter(|s| s.info().sow.contains(month))
            .collect();
        if in_season.is_empty() {
            ui.weak("Nothing to sow this month.");
        }
        ui.horizontal_wrapped(|ui| {
            for species in in_season {
                let info = species.info();
                let response = ui
                    .selectable_label(armed == Some(species), species.name())
                    .on_hover_ui(|ui| {
                        ui.label(format!("Ready after about {} days", info.days_to_maturity));
                        info.sow.show(ui, month);
                    });
                if response.clicked() {
                    action = Some(ListAction::Arm(species));
                } else if response.hovered() && action.is_none() {
                    action = Some(ListAction::Hover(Lifespan::new(species, date)));
                }
            }
        });
        action
    }
}

impl OpenGarden {
    pub(crate) fn apply_list_action(&mut self, action: ListAction, shift: bool) {
        match action {
            ListAction::Select(id) => {
                if !shift {
                    self.selected = vec![id];
                } else if let Some(i) = self.selected.iter().position(|s| *s == id) {
                    self.selected.remove(i);
                } else {
                    self.selected.push(id);
                }
            }
            ListAction::SelectMany(ids) => self.selected = ids,
            ListAction::Zoom(id) => self.zoom_to(id),
            ListAction::Arm(species) => self.arm_brush(species),
            ListAction::Delete(id) => {
                let label = self.beet.plants().get(&id).map_or_else(
                    || "Deleted plant".to_owned(),
                    |p| format!("Deleted {} #{id}", p.name()),
                );
                self.commit(label, Edit::Remove(id));
            }
            ListAction::Hover(span) => self.hover_span = Some(span),
        }
    }

    /// Selects a species for the plant brush, like clicking its tile in the palette.
    pub(crate) fn arm_brush(&mut self, species: Species) {
        self.brush.select(species);
        self.grid.spacing = Vec2::splat(species.spacing());
        if self.tool != Tool::Grid {
            self.tool = Tool::Plant;
        }
    }

    /// Sets the last watered date of these plants to the viewed date (one undo step).
    pub(crate) fn mark_watered(&mut self, ids: &[PlantId]) {
        let edits: Vec<Edit> = ids
            .iter()
            .filter_map(|id| {
                let plant = self.beet.plants().get(id)?;
                Some(Edit::Insert(*id, plant.with_watered(self.date)))
            })
            .collect();
        if !edits.is_empty() {
            let n = edits.len();
            self.commit(format!("Watered {}", n_plants(n)), Edit::Batch(edits));
        }
    }
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, vec2};
    use jiff::civil::date;

    use super::*;

    #[test]
    fn finds_ready_overdue_and_thirsty_plants() {
        let today = date(2026, 6, 1);
        let mut beet = Beet::new(Pos2::ZERO, vec2(1200.0, 3000.0));
        beet.generate_demo_plants(today);
        let total = beet.plants().len();

        // Demo plants are three quarters grown and were last watered when planted.
        let now = Todo::new(&beet, today);
        assert!(now.ready.iter().all(Vec::is_empty));
        assert!(now.overdue.is_empty());
        assert_eq!(now.thirsty.len(), total);

        // A year later every harvest window is over.
        let later = Todo::new(&beet, time::add_days(today, 400));
        assert!(later.ready.iter().all(Vec::is_empty));
        assert_eq!(later.overdue.len(), total);
    }
}
