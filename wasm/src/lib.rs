//! Frontière JS ↔ Rust : reçoit des pixels RGBA plats, rend des pixels RGBA plats.
//!   - valide les données ;
//!   - traduit JS ↔ core ;
//!   - délègue au core.

use wasm_bindgen::prelude::*;

use imgproc_core::{self, FilterOptions, Img, ParamKind};

/// Reconstruit une Img depuis un buffer RGBA plat JS
/// Retourne Err si problème de taille
fn img_from_raw(data: &[u8], width: u32, height: u32) -> Result<Img, String> {
    // JS envoie des pixels comme un tableau d'octets (4 par pixel – RGBA)
    let expected = (width as usize) * (height as usize) * 4;

    // contrôle de la taille
    if data.len() != expected {
        return Err(format!(
            "buffer de {len} octets, incompatible avec {width}×{height}×4 ({expected} attendus)",
            len = data.len()
        ));
    }

    Img::from_raw(width, height, data.to_vec())
        .ok_or_else(|| "impossible de reconstruire l'image".to_string())
}

/// Construit les options depuis le paramètre unique envoyé par le JS.
/// Le kind du filtre (param_kind) décide de l'interprétation du nombre.
fn opts_from_param(filter: &str, param: f64) -> Result<FilterOptions, String> {
    let mut opts = FilterOptions::default();

    match imgproc_core::param_kind(filter) {
        Some(ParamKind::Threshold) => {
            if !(0.0..=255.0).contains(&param) {
                return Err(format!("seuil invalide : {param} (0–255 attendu)"));
            }
            opts.threshold = param as f32;
        }
        Some(ParamKind::BlockSize) => {
            if param < 1.0 || param.fract() != 0.0 {
                return Err(format!(
                    "taille de bloc invalide : {param} (entier ≥ 1 attendu)"
                ));
            }
            opts.block_size = param as u32;
        }
        Some(ParamKind::Radius) => {
            if param < 1.0 || param.fract() != 0.0 {
                return Err(format!("rayon invalide : {param} (entier ≥ 1 attendu)"));
            }
            opts.radius = param as u32;
        }
        None => {} // gray/invert : le JS envoie 0, on l'ignore poliment
    }

    Ok(opts)
}

/// Applique un filtre sur un buffer RGBA plat.
///
/// `filter` : "gray" | "invert" | "sobel" | "pixelate" | "blur"
/// `data`   : pixels RGBA, 4 octets par pixel, ordre ligne par ligne
/// `param`  : le paramètre du filtre (seuil / bloc / rayon) — 0 si sans objet
#[wasm_bindgen] // permet d'être accessible côté JS
pub fn apply_filter(
    filter: &str,
    data: &[u8],
    width: u32,
    height: u32,
    param: f64,
) -> Result<Vec<u8>, JsValue> {
    console_error_panic_hook::set_once();

    if !imgproc_core::is_valid(filter) {
        return Err(JsValue::from_str(&format!("filtre inconnu : '{filter}'")));
    }

    let mut img = img_from_raw(data, width, height).map_err(|e| JsValue::from_str(&e))?;
    let opts = opts_from_param(filter, param).map_err(|e| JsValue::from_str(&e))?;

    imgproc_core::apply(filter, &mut img, &opts);

    Ok(img.into_raw())
}

/// Applique une chaîne de filtres sur un buffer RGBA plat.
///
/// `filters` contient les noms séparés par des virgules et `params` le
/// paramètre correspondant à chaque filtre. Une chaîne vide retourne l'image
/// sans modification.
#[wasm_bindgen]
pub fn apply_filters(
    filters: &str,
    params: &[f64],
    data: &[u8],
    width: u32,
    height: u32,
) -> Result<Vec<u8>, JsValue> {
    console_error_panic_hook::set_once();

    let filters = if filters.is_empty() {
        Vec::new()
    } else {
        filters.split(',').collect()
    };

    if params.len() != filters.len() {
        return Err(JsValue::from_str(&format!(
            "{} paramètres reçus pour {} filtres",
            params.len(),
            filters.len(),
        )));
    }

    for filter in &filters {
        if !imgproc_core::is_valid(filter) {
            return Err(JsValue::from_str(&format!("filtre inconnu : '{filter}'")));
        }
    }

    let mut img = img_from_raw(data, width, height).map_err(|e| JsValue::from_str(&e))?;

    for (filter, param) in filters.into_iter().zip(params) {
        let opts = opts_from_param(filter, *param).map_err(|e| JsValue::from_str(&e))?;

        imgproc_core::apply(filter, &mut img, &opts);
    }

    Ok(img.into_raw())
}
