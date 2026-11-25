mod blur;
mod gray;
mod invert;
mod pixelate;
mod sobel;

pub use blur::apply_blur;
pub use gray::apply_grayscale;
pub use invert::apply_invert;
pub use pixelate::apply_pixelate;
pub use sobel::apply_sobel;

/// Type commun à tous les filtres : RGBA 8 bits sur buffer plat
pub type Img = image::ImageBuffer<image::Rgba<u8>, Vec<u8>>;

/// Liste des filtres disponibles — sert à la validation ET à l'usage
pub const FILTERS: [&str; 5] = ["gray", "invert", "sobel", "pixelate", "blur"];

/// Filtre par défaut (premier de la liste)
pub const DEFAULT_FILTER: &str = FILTERS[0];

/// Valeurs par défaut des paramètres de filtres
pub const DEFAULT_THRESHOLD: f32 = 0.0;
pub const DEFAULT_BLOCK_SIZE: u32 = 16;
pub const DEFAULT_RADIUS: u32 = 20;

/// Options communes aux filtres
#[derive(Debug, Clone)]
pub struct FilterOptions {
    /// Seuil de contour pour Sobel (0 = pas de seuillage)
    pub threshold: f32,
    /// Taille des blocs pour Pixelate (≥ 1)
    pub block_size: u32,
    /// Rayon pour Blur (≥ 1)
    pub radius: u32,
}

impl Default for FilterOptions {
    fn default() -> Self {
        Self {
            threshold: DEFAULT_THRESHOLD,
            block_size: DEFAULT_BLOCK_SIZE,
            radius: DEFAULT_RADIUS,
        }
    }
}

/// Le genre de paramètre qu'un filtre attend (None : aucun paramètre)
#[derive(Debug, Clone, Copy)]
pub enum ParamKind {
    /// Seuil de contour (magnitude minimale) – sobel
    Threshold,
    /// Taille de bloc en pixels – pixelate
    BlockSize,
    /// Rayon du flou – blur
    Radius,
}

/// La valeur d'un paramètre de filtre, telle que saisie par l'utilisateur
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Param {
    /// Seuil de contour — sobel
    Threshold(f32),
    /// Taille de bloc en pixels — pixelate
    BlockSize(u32),
    /// Rayon du flou – blur
    Radius(u32),
}

/// Quel genre de paramètre ce filtre attend-il ?
pub fn param_kind(filter: &str) -> Option<ParamKind> {
    match filter {
        "sobel" => Some(ParamKind::Threshold),
        "pixelate" => Some(ParamKind::BlockSize),
        "blur" => Some(ParamKind::Radius),
        _ => None,
    }
}

/// Le filtre est-il dans le catalogue ?
pub fn is_valid(filter: &str) -> bool {
    FILTERS.contains(&filter)
}

/// Applique le filtre nommé `filter` sur l'image (validé en amont par main.rs)
pub fn apply(filter: &str, img: &mut Img, opts: &FilterOptions) {
    match filter {
        "gray" => apply_grayscale(img),
        "invert" => apply_invert(img),
        "sobel" => apply_sobel(img, opts.threshold),
        "pixelate" => apply_pixelate(img, opts.block_size),
        "blur" => apply_blur(img, opts.radius),
        _ => unreachable!("filtre validé en amont"),
    }
}

/// Pondérations luminance ITU-R BT.709
/// https://fr.wikipedia.org/wiki/Niveau_de_gris#:~:text=recommandation%20709
const LUMA_R: f32 = 0.2126;
const LUMA_G: f32 = 0.7152;
const LUMA_B: f32 = 0.0722;

/// Luminance perceptuelle d'un pixel RGBA (0.0 – 255.0)
pub fn luminance(px: &image::Rgba<u8>) -> f32 {
    LUMA_R * px[0] as f32 + LUMA_G * px[1] as f32 + LUMA_B * px[2] as f32
}
