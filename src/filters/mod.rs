mod gray;
mod invert;
mod sobel;

pub use gray::apply_grayscale;
pub use invert::apply_invert;
pub use sobel::apply_sobel;

pub type Img = image::ImageBuffer<image::Rgba<u8>, Vec<u8>>;

pub fn apply(filter: &str, img: &mut Img, opts: &FilterOptions) {
    match filter {
        "gray" => apply_grayscale(img),
        "invert" => apply_invert(img),
        "sobel" => apply_sobel(img, opts.threshold),
        _ => unreachable!("filtre dans main.rs"),
    }
}

pub const FILTERS: [&str; 3] = ["gray", "invert", "sobel"];
pub const DEFAULT_FILTER: &str = FILTERS[0];
pub const THRESHOLD_FILTERS: [&str; 1] = ["sobel"];

pub fn is_valid(filter: &str) -> bool {
    FILTERS.contains(&filter)
}

pub fn supports_threshold(filter: &str) -> bool {
    THRESHOLD_FILTERS.contains(&filter)
}

/// Options des filtres
#[derive(Debug, Clone)]
pub struct FilterOptions {
    /// Seuil de contour pour Sobel (0 = pas de seuil)
    pub threshold: f32,
}

impl Default for FilterOptions {
    fn default() -> Self {
        Self { threshold: 0.0 }
    }
}
