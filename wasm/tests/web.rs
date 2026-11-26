//! Tests de la frontière — exécutés dans un vrai navigateur.
//! Lancer : wasm-pack test --headless --firefox wasm
#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

use imgproc_wasm::apply_filter;

// Red opaque 2×1, utilisé par plusieurs tests
fn red_2px() -> Vec<u8> {
    vec![255, 0, 0, 255, 255, 0, 0, 255]
}

#[wasm_bindgen_test]
fn short_buffer_is_rejected_with_message() {
    let err = apply_filter("invert", &[1, 2, 3], 2, 1, 0.0).unwrap_err();
    assert!(err.as_string().unwrap().contains("octets"));
}

#[wasm_bindgen_test]
fn threshold_out_of_range_is_rejected() {
    let err = apply_filter("sobel", &red_2px(), 2, 1, 300.0).unwrap_err();
    assert!(err.as_string().unwrap().contains("seuil invalide"));
}

#[wasm_bindgen_test]
fn block_size_below_one_is_rejected() {
    let err = apply_filter("pixelate", &red_2px(), 2, 1, 0.0).unwrap_err();
    assert!(err.as_string().unwrap().contains("taille de bloc invalide"));
}

#[wasm_bindgen_test]
fn non_integer_block_size_is_rejected() {
    let err = apply_filter("pixelate", &red_2px(), 2, 1, 2.5).unwrap_err();
    assert!(err.as_string().unwrap().contains("taille de bloc invalide"));
}

#[wasm_bindgen_test]
fn radius_below_one_is_rejected() {
    let err = apply_filter("blur", &red_2px(), 2, 1, 0.0).unwrap_err();
    assert!(err.as_string().unwrap().contains("rayon invalide"));
}

#[wasm_bindgen_test]
fn non_integer_radius_is_rejected() {
    let err = apply_filter("blur", &red_2px(), 2, 1, 2.5).unwrap_err();
    assert!(err.as_string().unwrap().contains("rayon invalide"));
}

#[wasm_bindgen_test]
fn invert_red_gives_cyan() {
    let out = apply_filter("invert", &red_2px(), 2, 1, 0.0).unwrap();
    assert_eq!(&out[..4], &[0, 255, 255, 255]);
}

#[wasm_bindgen_test]
fn pixelate_1_leaves_uniform_unchanged() {
    let out = apply_filter("pixelate", &red_2px(), 2, 1, 1.0).unwrap();
    assert_eq!(out, red_2px());
}

#[wasm_bindgen_test]
fn blur_large_radius_flattens_to_average() {
    // r=10 >> taille 2 : tout le monde converge vers la moyenne du rouge
    let out = apply_filter("blur", &red_2px(), 2, 1, 10.0).unwrap();
    assert_eq!(out, vec![255, 0, 0, 255, 255, 0, 0, 255]);
}

#[wasm_bindgen_test]
fn sobel_uniform_gives_black_with_alpha() {
    let out = apply_filter("sobel", &red_2px(), 2, 1, 40.0).unwrap();
    assert_eq!(out, vec![0, 0, 0, 255, 0, 0, 0, 255]);
}

#[wasm_bindgen_test]
fn unknown_filter_is_rejected_with_message() {
    let err = apply_filter("zoom", &red_2px(), 2, 1, 0.0).unwrap_err();
    assert!(err.as_string().unwrap().contains("filtre inconnu"));
}
