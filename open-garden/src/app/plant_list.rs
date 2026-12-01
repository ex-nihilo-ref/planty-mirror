//! The plant list in the left panel
use egui::{
    Align2, Color32, ComboBox, Painter, Rect, Response, ScrollArea, Sense, TextEdit, TextStyle, Ui,
    pos2, vec2,
};
use planty_protocol::PlantId;

use crate::{
    app::OpenGarden,
    beet::Beet,
    icons::draw_drop,
    plant::Plant,
    season::Lifespan,
    species::Species,
    theme::{GROWTH, HARVEST},
    time::Date,
};

const ROW_HEIGHT: f32 = 20.0;
const LIST_HEIGHT: f32 = 360.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SortBy {
    #[default]
    Id,
    Planted,
    Progress,
}

impl SortBy {
    const ALL: [Self; 3] = [Self::Id, Self::Planted, Self::Progress];

    fn label(self) -> &'static str {
        match self {
            Self::Id => "Number",
            Self::Planted => "Planting date",
            Self::Progress => "Growth",
        }
    }
}

pub(crate) enum ListAction {
    Select(PlantId),
    SelectMany(Vec<PlantId>),
    Zoom(PlantId),
    Delete(PlantId),
    Arm(Species),
    Hover(Lifespan),
}

#[derive(Default)]
pub(crate) struct PlantList {
    search: String,
    sort: SortBy,
    expanded: Vec<Species>,
    seen: Vec<PlantId>,
    reveal: Option<PlantId>,
    visible: (usize, usize),
}

/// One row of the flattened list.
enum Line {
    Group {
        species: Species,
        ids: Vec<PlantId>,
        ready: usize,
        open: bool,
    },
    Plant(PlantId),
}

fn build_lines(
    beet: &Beet,
    search: &str,
    sort: SortBy,
    expanded: &[Species],
    date: Date,
) -> Vec<Line> {
    let query = search.trim().to_lowercase();
    let number = query.trim_start_matches('#');
    let mut buckets: Vec<Vec<(PlantId, &Plant)>> = vec![Vec::new(); Species::ALL.len()];
    for (id, plant) in beet.plants() {
        let hit = query.is_empty()
            || plant.name().to_lowercase().contains(&query)
            || id.value().to_string() == number;
        if hit {
            buckets[plant.species() as usize].push((*id, plant));
        }
    }

    let searching = !query.is_empty();
    let mut lines = Vec::new();
    for (species, mut bucket) in Species::ALL.into_iter().zip(buckets) {
        if bucket.is_empty() {
            continue;
        }
        match sort {
            SortBy::Id => {}
            SortBy::Planted => bucket.sort_by_key(|(_, p)| p.planted()),
            SortBy::Progress => {
                bucket.sort_by(|(_, a), (_, b)| b.progress(date).total_cmp(&a.progress(date)));
            }
        }
        let open = searching || expanded.contains(&species);
        lines.push(Line::Group {
            species,
            ids: bucket.iter().map(|(id, _)| *id).collect(),
            ready: bucket
                .iter()
                .filter(|(_, p)| p.is_mature(date) && !p.is_overdue(date))
                .count(),
            open,
        });
        if open {
            lines.extend(bucket.iter().map(|(id, _)| Line::Plant(*id)));
        }
    }
    lines
}

impl PlantList {
    pub(crate) fn ui(
        &mut self,
        ui: &mut Ui,
        beet: &Beet,
        selected: &[PlantId],
        date: Date,
    ) -> Option<ListAction> {
        self.search_row(ui);

        if selected != self.seen.as_slice() {
            self.seen = selected.to_vec();
            self.reveal = selected.last().copied();
        }
        let mut lines = build_lines(beet, &self.search, self.sort, &self.expanded, date);
        let scroll_to = self
            .reveal
            .take()
            .and_then(|id| self.reveal_row(beet, id, &mut lines, date));
        if lines.is_empty() {
            ui.weak("No plants.");
            return None;
        }

        let mut area = ScrollArea::vertical()
            .id_salt("plant_list")
            .max_height(LIST_HEIGHT)
            .auto_shrink([false, true]);
        if let Some(row) = scroll_to {
            #[allow(clippy::cast_precision_loss)]
            let offset = (row as f32 - 2.0).max(0.0) * ROW_HEIGHT;
            area = area.vertical_scroll_offset(offset);
        }

        let mut action = None;
        ui.scope(|ui| {
            // Rows are packed without spacing so `show_rows` computes the right height.
            ui.spacing_mut().item_spacing.y = 0.0;
            area.show_rows(ui, ROW_HEIGHT, lines.len(), |ui, range| {
                self.visible = (range.start, range.end);
                for line in &lines[range] {
                    let clicked = match line {
                        Line::Group {
                            species,
                            ids,
                            ready,
                            open,
                        } => self.group_row(ui, *species, ids, *ready, *open),
                        Line::Plant(id) => beet.plants().get(id).and_then(|plant| {
                            plant_row(ui, *id, plant, selected.contains(id), date)
                        }),
                    };
                    action = action.take().or(clicked);
                }
            });
        });
        action
    }

    fn search_row(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text("Search species or #number")
                    .desired_width(ui.available_width() * 0.6),
            );
            ComboBox::from_id_salt("plant_sort")
                .selected_text(self.sort.label())
                .show_ui(ui, |ui| {
                    for sort in SortBy::ALL {
                        ui.selectable_value(&mut self.sort, sort, sort.label());
                    }
                });
        });
    }

    /// Opens the group of `id`. Returns the row to scroll to, unless it is visible already.
    fn reveal_row(
        &mut self,
        beet: &Beet,
        id: PlantId,
        lines: &mut Vec<Line>,
        date: Date,
    ) -> Option<usize> {
        let species = beet.plants().get(&id)?.species();
        let find = |lines: &[Line]| {
            lines
                .iter()
                .position(|l| matches!(l, Line::Plant(p) if *p == id))
        };

        if !self.expanded.contains(&species) {
            self.expanded.push(species);
        }
        *lines = build_lines(beet, &self.search, self.sort, &self.expanded, date);
        let mut row = find(lines);
        if row.is_none() && !self.search.is_empty() {
            self.search.clear(); // the filter hides the plant
            *lines = build_lines(beet, &self.search, self.sort, &self.expanded, date);
            row = find(lines);
        }
        row.filter(|r| *r < self.visible.0 || *r >= self.visible.1)
    }

    fn group_row(
        &mut self,
        ui: &mut Ui,
        species: Species,
        ids: &[PlantId],
        ready: usize,
        open: bool,
    ) -> Option<ListAction> {
        let (rect, response) = row(ui, false);
        let visuals = ui.visuals();
        let painter = ui.painter();
        let font = TextStyle::Body.resolve(ui.style());
        let arrow = if open { "▼" } else { "▶" };
        painter.text(
            rect.left_center() + vec2(4.0, 0.0),
            Align2::LEFT_CENTER,
            format!("{arrow} {}", species.name()),
            font.clone(),
            visuals.strong_text_color(),
        );
        let right = painter.text(
            rect.right_center() - vec2(8.0, 0.0),
            Align2::RIGHT_CENTER,
            ids.len().to_string(),
            font.clone(),
            visuals.weak_text_color(),
        );
        if ready > 0 {
            painter.text(
                right.left_center() - vec2(10.0, 0.0),
                Align2::RIGHT_CENTER,
                format!("{ready} ready"),
                font,
                HARVEST,
            );
        }

        if response.clicked() {
            if let Some(i) = self.expanded.iter().position(|s| *s == species) {
                self.expanded.remove(i);
            } else {
                self.expanded.push(species);
            }
        }
        let mut action = None;
        response.context_menu(|ui| {
            if ui.button(format!("Select all {}", ids.len())).clicked() {
                action = Some(ListAction::SelectMany(ids.to_vec()));
            }
        });
        action
    }
}

fn plant_row(
    ui: &mut Ui,
    id: PlantId,
    plant: &Plant,
    selected: bool,
    date: Date,
) -> Option<ListAction> {
    let (rect, response) = row(ui, selected);
    let visuals = ui.visuals();
    let painter = ui.painter();
    let color = if selected {
        visuals.selection.stroke.color
    } else {
        visuals.text_color()
    };
    painter.text(
        rect.left_center() + vec2(22.0, 0.0),
        Align2::LEFT_CENTER,
        format!(
            "#{}   x {:.0}  y {:.0}",
            id.value(),
            plant.pos().x,
            plant.pos().y
        ),
        TextStyle::Body.resolve(ui.style()),
        color,
    );
    progress_bar(painter, rect, plant, date, visuals.extreme_bg_color);
    if plant.needs_water(date) {
        draw_drop(painter, rect.left_center() + vec2(11.0, 0.0), 12.0);
    }

    let status = if plant.age_days(date) < 0 {
        "Planned for"
    } else {
        "Planted"
    };
    let response = response.on_hover_text(format!(
        "{status} {} · {:.0} % grown\nLast watered {}",
        plant.planted(),
        100.0 * plant.progress(date),
        plant.watered(),
    ));

    let mut action = None;
    if response.double_clicked() {
        action = Some(ListAction::Zoom(id));
    } else if response.clicked() {
        action = Some(ListAction::Select(id));
    }
    if action.is_none() && response.hovered() {
        action = Some(ListAction::Hover(plant.lifespan()));
    }
    response.context_menu(|ui| {
        if ui.button("Zoom to").clicked() {
            action = Some(ListAction::Zoom(id));
        }
        if ui.button("Delete").clicked() {
            action = Some(ListAction::Delete(id));
        }
    });
    action
}

fn progress_bar(painter: &Painter, row: Rect, plant: &Plant, date: Date, track: Color32) {
    let bar = Rect::from_min_size(
        pos2(row.right() - 56.0, row.center().y - 3.0),
        vec2(48.0, 6.0),
    );
    painter.rect_filled(bar, 2.0, track);
    let progress = plant.progress(date);
    if progress > 0.0 {
        let fill = Rect::from_min_size(bar.min, vec2(bar.width() * progress, bar.height()));
        let colour = if plant.is_overdue(date) {
            Color32::from_gray(120)
        } else if plant.is_mature(date) {
            HARVEST
        } else {
            GROWTH
        };
        painter.rect_filled(fill, 2.0, colour);
    }
}

impl OpenGarden {
    /// Centres the canvas on a plant and zooms in until its footprint is easy to see.
    pub(crate) fn zoom_to(&mut self, id: PlantId) {
        if let Some(plant) = self.beet.plants().get(&id) {
            let scale = self.camera.scale.max(40.0 / plant.size().max(1.0));
            self.camera.focus(plant.pos(), scale);
        }
    }
}

/// A full-width clickable row with the selection or hover background.
fn row(ui: &mut Ui, selected: bool) -> (Rect, Response) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    let visuals = ui.visuals();
    if selected {
        ui.painter()
            .rect_filled(rect, 2.0, visuals.selection.bg_fill);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, 2.0, visuals.widgets.hovered.weak_bg_fill);
    }
    (rect, response)
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, vec2};
    use jiff::civil::date;

    use super::*;

    #[test]
    fn groups_by_species_and_filters() {
        let today = date(2026, 6, 1);
        let mut beet = Beet::new(Pos2::ZERO, vec2(1200.0, 3000.0));
        beet.generate_demo_plants(today);

        let closed = build_lines(&beet, "", SortBy::Id, &[], today);
        assert!(closed.iter().all(|l| matches!(l, Line::Group { .. })));

        let name = beet.plants().values().next().unwrap().name();
        let found = build_lines(&beet, &name.to_lowercase(), SortBy::Id, &[], today);
        assert!(
            matches!(found.first(), Some(Line::Group { species, .. }) if species.name() == name)
        );
        assert!(found.len() > 1);
        assert!(found.iter().skip(1).all(|l| matches!(l, Line::Plant(_))));
    }
}
