use egui::{Event, Vec2};

use crate::{
    app::{OpenGarden, actions::clamp_shift},
    beet::Beet,
    edit::Edit,
    plant::Plant,
    time::{self, Date},
};

#[derive(serde::Deserialize, serde::Serialize)]
struct PlantClip {
    planty_plants: Vec<Plant>,
}

impl OpenGarden {
    pub(crate) fn handle_clipboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let copy = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy)));
        let cut = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Cut)));
        if copy || cut {
            let plants = self.selected_plants();
            if !plants.is_empty()
                && let Ok(json) = serde_json::to_string(&PlantClip {
                    planty_plants: plants,
                })
            {
                ctx.copy_text(json);
            }
            if cut {
                self.delete_selected();
            }
        }

        let pasted = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Paste(text) => Some(text.clone()),
                _ => None,
            })
        });
        if let Some(text) = pasted {
            if let Ok(clip) = serde_json::from_str::<PlantClip>(&text) {
                self.paste_plants(clip.planty_plants);
            } else {
                match serde_json::from_str::<Beet>(&text) {
                    Ok(beet) => {
                        self.commit("Pasted garden", Edit::Replace(Box::new(beet.validated())));
                    }
                    Err(err) => log::warn!("Clipboard is neither plants nor a garden: {err}"),
                }
            }
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn paste_plants(&mut self, plants: Vec<Plant>) {
        let plants: Vec<Plant> = plants
            .into_iter()
            .filter(|p| {
                p.size().is_finite()
                    && p.size() > 0.0
                    && p.pos().x.is_finite()
                    && p.pos().y.is_finite()
            })
            .collect();
        if plants.is_empty() {
            return;
        }

        let sum = plants.iter().fold(Vec2::ZERO, |a, p| a + p.pos().to_vec2());
        let centroid = (sum / plants.len() as f32).to_pos2();
        let target = self
            .hover
            .or(self.cursor)
            .unwrap_or(centroid + Vec2::new(100.0, 100.0));
        let delta = clamp_shift(
            self.beet.bounds(),
            plants.iter().map(Plant::pos),
            target - centroid,
        );
        self.insert_copies(
            "Pasted",
            plants.into_iter().map(|p| p.moved_by(delta)).collect(),
        );
    }

    pub(crate) fn set_date(&mut self, date: Date) {
        if date != self.date {
            self.date = date;
            self.robot.clear();
        }
    }

    pub(crate) fn shift_date(&mut self, days: i32) {
        self.set_date(time::add_days(self.date, days));
    }
}
