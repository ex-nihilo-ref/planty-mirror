use egui::{Ui, Vec2};
use planty_protocol::PlantId;

use super::plant_list::ListAction;
use crate::{
    app::OpenGarden,
    beet::Beet,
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
}

impl Todo {
    pub(crate) fn new(beet: &Beet, date: Date) -> Self {
        let mut ready = vec![Vec::new(); Species::ALL.len()];
        let mut overdue = Vec::new();
        for (id, plant) in beet.plants() {
            if plant.is_overdue(date) {
                overdue.push(*id);
            } else if plant.is_mature(date) {
                ready[plant.species() as usize].push(*id);
            }
        }
        Self { ready, overdue }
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
                        .on_hover_text("Select these plants")
                        .clicked()
                {
                    action = Some(ListAction::SelectMany(ids.clone()));
                }
            }
        });
        if total > 0
            && ui
                .button("Harvest all")
                .on_hover_text("Remove all ready plants (undoable)")
                .clicked()
        {
            let ids = self.ready.iter().flatten().copied().collect();
            action = Some(ListAction::Remove("Harvested", ids));
        }

        if !self.overdue.is_empty() {
            ui.add_space(6.0);
            ui.strong(format!("Past harvest ({})", self.overdue.len()));
            ui.horizontal(|ui| {
                if ui
                    .button(format!("Select all {}", self.overdue.len()))
                    .on_hover_text(
                        "The harvest window of these plants is over. Time to clear the bed?",
                    )
                    .clicked()
                {
                    action = Some(ListAction::SelectMany(self.overdue.clone()));
                }
                if ui
                    .button("Clear")
                    .on_hover_text("Remove them (undoable)")
                    .clicked()
                {
                    action = Some(ListAction::Remove("Cleared", self.overdue.clone()));
                }
            });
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
            ListAction::Select(id) => self.select_plant(id, shift),
            ListAction::SelectMany(ids) => self.selected = ids,
            ListAction::Zoom(id) => self.zoom_to(id),
            ListAction::Arm(species) => self.arm_brush(species),
            ListAction::Hover(span) => self.hover_span = Some(span),
            ListAction::Delete(id) => self.delete_plants(&[id]),
            ListAction::Remove(verb, ids) => self.remove_plants(verb, &ids),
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
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, vec2};
    use jiff::civil::date;

    use super::*;

    #[test]
    fn finds_ready_and_overdue_plants() {
        let today = date(2026, 6, 1);
        let mut beet = Beet::new(Pos2::ZERO, vec2(1200.0, 3000.0));
        beet.generate_demo_plants(today);
        let total = beet.plants().len();

        // Demo plants are three quarters grown.
        let now = Todo::new(&beet, today);
        assert!(now.ready.iter().all(Vec::is_empty));
        assert!(now.overdue.is_empty());

        // A year later every harvest window is over.
        let later = Todo::new(&beet, time::add_days(today, 400));
        assert!(later.ready.iter().all(Vec::is_empty));
        assert_eq!(later.overdue.len(), total);
    }
}
