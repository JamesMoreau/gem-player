use egui::{Image, TextureFilter, TextureOptions, Ui, Vec2, include_image};

use crate::artwork::Artwork;

pub fn artwork_ui(ui: &mut Ui, artwork: &Artwork, width: f32) {
    let artwork = match artwork {
        Artwork::Available(uri) => Image::from_uri(uri),
        Artwork::Unavailable => Image::new(include_image!("../../../assets/icon.png")),
    };

    ui.add(
        artwork
            .texture_options(TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear)))
            .show_loading_spinner(false)
            .fit_to_exact_size(Vec2::splat(width))
            .maintain_aspect_ratio(false)
            .corner_radius(4.0),
    );
}
