//! Everything the user can trigger with a key, a menu entry or the context menu.
use egui::{Button, Context, Key, KeyboardShortcut, Modifiers, Rect, Ui, Vec2};

use crate::{OpenGarden, activity::n_plants, edit::Edit, plant::Plant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Redo,
    Undo,
    Copy,
    Cut,
    Duplicate,
    Delete,
    SelectAll,
    ZoomToSelection,
    WaterToday,
    PlantedToday,
    ResetView,
    ZoomIn,
    ZoomOut,
}

impl Action {
    pub(crate) const ALL: [Self; 13] = [
        Self::Redo,
        Self::Undo,
        Self::Copy,
        Self::Cut,
        Self::Duplicate,
        Self::Delete,
        Self::SelectAll,
        Self::ZoomToSelection,
        Self::WaterToday,
        Self::PlantedToday,
        Self::ResetView,
        Self::ZoomIn,
        Self::ZoomOut,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Redo => "Redo",
            Self::Undo => "Undo",
            Self::Copy => "Copy",
            Self::Cut => "Cut",
            Self::Duplicate => "Duplicate",
            Self::Delete => "Delete",
            Self::SelectAll => "Select all",
            Self::ZoomToSelection => "Zoom to selection",
            Self::WaterToday => "Watered today",
            Self::PlantedToday => "Planted today",
            Self::ResetView => "Reset view",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
        }
    }

    /// Copy and cut are missing on purpose: egui turns Ctrl+C and Ctrl+X into clipboard events.
    fn shortcuts(self) -> Vec<KeyboardShortcut> {
        let command = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        match self {
            Self::Redo => vec![
                KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z),
                command(Key::Y),
            ],
            Self::Undo => vec![command(Key::Z)],
            Self::Duplicate => vec![command(Key::D)],
            Self::SelectAll => vec![command(Key::A)],
            Self::Delete => vec![KeyboardShortcut::new(Modifiers::NONE, Key::Delete)],
            _ => Vec::new(),
        }
    }
}

impl OpenGarden {
    fn action_label(&self, action: Action) -> String {
        match action {
            Action::Undo => self
                .history
                .undo_label()
                .map_or_else(|| "Undo".to_owned(), |l| format!("Undo {l}")),
            Action::Redo => self
                .history
                .redo_label()
                .map_or_else(|| "Redo".to_owned(), |l| format!("Redo {l}")),
            _ => action.label().to_owned(),
        }
    }

    fn action_enabled(&self, action: Action) -> bool {
        let has_selection = !self.selected.is_empty();
        match action {
            Action::Undo => self.history.can_undo(),
            Action::Redo => self.history.can_redo(),
            Action::SelectAll => !self.beet.plants().is_empty(),
            Action::Copy
            | Action::Cut
            | Action::Duplicate
            | Action::Delete
            | Action::ZoomToSelection
            | Action::WaterToday
            | Action::PlantedToday => has_selection,
            Action::ResetView | Action::ZoomIn | Action::ZoomOut => true,
        }
    }

    pub(crate) fn perform(&mut self, ctx: &Context, action: Action) {
        let date = self.date;
        match action {
            Action::Undo => self.undo(),
            Action::Redo => self.redo(),
            Action::Copy => self.copy_selection(ctx, false),
            Action::Cut => self.copy_selection(ctx, true),
            Action::Duplicate => self.duplicate_selected(),
            Action::Delete => self.delete_selected(),
            Action::SelectAll => self.select_all(),
            Action::ZoomToSelection => self.zoom_to_selection(),
            Action::WaterToday => {
                let ids = self.selected.clone();
                self.mark_watered(&ids);
            }
            Action::PlantedToday => {
                self.commit_selected("Changed planting date of", move |p| p.with_planted(date));
            }
            Action::ResetView => self.camera.reset(),
            Action::ZoomIn => self.camera.zoom(1.25),
            Action::ZoomOut => self.camera.zoom(0.80),
        }
    }

    /// Triggers the actions whose key was pressed this frame.
    pub(crate) fn run_shortcuts(&mut self, ctx: &Context) {
        for action in Action::ALL {
            for shortcut in action.shortcuts() {
                if ctx.input_mut(|i| i.consume_shortcut(&shortcut)) {
                    self.perform(ctx, action);
                }
            }
        }
    }

    /// A menu entry: label with shortcut, greyed out when the action doesn't apply.
    pub(crate) fn menu_item(&mut self, ui: &mut Ui, action: Action) {
        let mut button = Button::new(self.action_label(action));
        if let Some(shortcut) = action.shortcuts().first() {
            button = button.shortcut_text(ui.ctx().format_shortcut(shortcut));
        }
        if ui
            .add_enabled(self.action_enabled(action), button)
            .clicked()
        {
            let ctx = ui.ctx().clone();
            self.perform(&ctx, action);
        }
    }

    fn zoom_to_selection(&mut self) {
        let bounds = self
            .selected
            .iter()
            .filter_map(|id| self.beet.plants().get(id))
            .map(|p| Rect::from_center_size(p.pos(), Vec2::splat(2.0 * p.size())))
            .reduce(Rect::union);
        if let Some(bounds) = bounds {
            self.camera.fit(bounds);
        }
    }

    pub(crate) fn insert_copies(&mut self, verb: &str, plants: Vec<Plant>) {
        if plants.is_empty() {
            return;
        }
        let label = format!("{verb} {}", n_plants(plants.len()));
        let mut ids = Vec::with_capacity(plants.len());
        let mut edits = Vec::with_capacity(plants.len());
        for plant in plants {
            let id = self.beet.alloc_id();
            ids.push(id);
            edits.push(Edit::Insert(id, plant.with_planted(self.date)));
        }
        self.commit(label, Edit::Batch(edits));
        self.selected = ids;
    }

    pub(crate) fn commit_duplicate(&mut self, delta: Vec2) {
        if delta == Vec2::ZERO {
            return;
        }
        let copies = self
            .selected_plants()
            .into_iter()
            .map(|p| p.moved_by(delta))
            .collect();
        self.insert_copies("Duplicated", copies);
    }

    fn duplicate_selected(&mut self) {
        const OFFSET: Vec2 = Vec2::new(100.0, 100.0);
        let mut delta = self.clamp_delta(OFFSET);
        if delta == Vec2::ZERO {
            delta = self.clamp_delta(-OFFSET); // selection is at the bottom-right edge
        }
        // If both are zero the copy lands exactly on top, which is acceptable.
        let copies = self
            .selected_plants()
            .into_iter()
            .map(|p| p.moved_by(delta))
            .collect();
        self.insert_copies("Duplicated", copies);
    }

    fn select_all(&mut self) {
        self.selected = self.beet.plants().keys().copied().collect();
    }
}
