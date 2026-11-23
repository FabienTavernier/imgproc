mod gray;
mod invert;

pub use gray::apply_grayscale;
pub use invert::apply_invert;

pub type Img = image::ImageBuffer<image::Rgba<u8>, Vec<u8>>;

pub fn apply(filter: &str, img: &mut Img) {
    match filter {
        "gray" => apply_grayscale(img),
        "invert" => apply_invert(img),
        _ => unreachable!("filtre dans main.rs"),
    }
}

pub const FILTERS: [&str; 2] = ["gray", "invert"];

pub const DEFAULT_FILTER: &str = FILTERS[0];

pub fn is_valid(filter: &str) -> bool {
    FILTERS.contains(&filter)
}
