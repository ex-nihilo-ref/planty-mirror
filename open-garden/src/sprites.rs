use egui::{
    Color32, Image, ImageSource, Painter, Pos2, Rect, Vec2, include_image, load::TexturePoll, pos2,
};

use crate::species::Species;

/// Raster sizes (in physical pixels) are limited to this range. Textures are cached per
/// species and size, so the cap bounds memory: a 512 px sprite is 1 MB.
const MIN_BUCKET: u32 = 32;
const MAX_BUCKET: u32 = 512;

fn source(species: Species) -> ImageSource<'static> {
    match species {
        Species::Lettuce => include_image!("../assets/plants/lettuce.svg"),
        Species::Romaine => include_image!("../assets/plants/romaine.svg"),
        Species::Spinach => include_image!("../assets/plants/spinach.svg"),
        Species::Kale => include_image!("../assets/plants/kale.svg"),
        Species::Chard => include_image!("../assets/plants/chard.svg"),
        Species::Arugula => include_image!("../assets/plants/arugula.svg"),
        Species::Tomato => include_image!("../assets/plants/tomato.svg"),
        Species::Pepper => include_image!("../assets/plants/pepper.svg"),
        Species::Eggplant => include_image!("../assets/plants/eggplant.svg"),
        Species::Cucumber => include_image!("../assets/plants/cucumber.svg"),
        Species::Zucchini => include_image!("../assets/plants/zucchini.svg"),
        Species::Bean => include_image!("../assets/plants/bean.svg"),
        Species::Pea => include_image!("../assets/plants/pea.svg"),
        Species::Strawberry => include_image!("../assets/plants/strawberry.svg"),
        Species::Carrot => include_image!("../assets/plants/carrot.svg"),
        Species::Radish => include_image!("../assets/plants/radish.svg"),
        Species::Beetroot => include_image!("../assets/plants/beetroot.svg"),
        Species::Onion => include_image!("../assets/plants/onion.svg"),
        Species::Garlic => include_image!("../assets/plants/garlic.svg"),
        Species::Potato => include_image!("../assets/plants/potato.svg"),
        Species::Broccoli => include_image!("../assets/plants/broccoli.svg"),
        Species::Cabbage => include_image!("../assets/plants/cabbage.svg"),
        Species::Basil => include_image!("../assets/plants/basil.svg"),
        Species::Parsley => include_image!("../assets/plants/parsley.svg"),
        Species::Chives => include_image!("../assets/plants/chives.svg"),
        Species::Cilantro => include_image!("../assets/plants/cilantro.svg"),
        Species::Dill => include_image!("../assets/plants/dill.svg"),
        Species::Mint => include_image!("../assets/plants/mint.svg"),
        Species::Thyme => include_image!("../assets/plants/thyme.svg"),
        Species::Marigold => include_image!("../assets/plants/marigold.svg"),
        Species::Nasturtium => include_image!("../assets/plants/nasturtium.svg"),
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn paint(painter: &Painter, centre: Pos2, radius: f32, species: Species) -> bool {
    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();

    // Rasterise at a power-of-two size and let the GPU scale it. Asking for the exact size
    // would rasterise and cache a new texture for every step of a zoom.
    let wanted = (2.0 * radius * ppp).ceil().max(1.0) as u32;
    let bucket = wanted.next_power_of_two().clamp(MIN_BUCKET, MAX_BUCKET);
    let request = Vec2::splat(bucket as f32 / ppp);

    match Image::new(source(species)).load_for_size(ctx, request) {
        Ok(TexturePoll::Ready { texture }) => {
            let rect = Rect::from_center_size(centre, Vec2::splat(2.0 * radius));
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id, rect, uv, Color32::WHITE);
            true
        }
        Ok(TexturePoll::Pending { .. }) => {
            ctx.request_repaint();
            false
        }
        Err(err) => {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| log::warn!("Could not load the {} sprite: {err}", species.name()));
            false
        }
    }
}
