//! Tests de la frontière — exécutés dans un vrai navigateur.
//! Lancer : wasm-pack test --headless --firefox wasm
#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

use imgproc_wasm::apply_filters;

// Red opaque 2×1, utilisé par plusieurs tests
fn red_2px() -> Vec<u8> {
    vec![255, 0, 0, 255, 255, 0, 0, 255]
}

#[wasm_bindgen_test]
fn short_buffer_is_rejected_with_message() {
    let err = apply_filters("invert", &[0.0], &[1, 2, 3], 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("octets"));
}

#[wasm_bindgen_test]
fn threshold_out_of_range_is_rejected() {
    let err = apply_filters("sobel", &[300.0], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("seuil invalide"));
}

#[wasm_bindgen_test]
fn block_size_below_one_is_rejected() {
    let err = apply_filters("pixelate", &[0.0], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("taille de bloc invalide"));
}

#[wasm_bindgen_test]
fn non_integer_block_size_is_rejected() {
    let err = apply_filters("pixelate", &[2.5], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("taille de bloc invalide"));
}

#[wasm_bindgen_test]
fn radius_below_one_is_rejected() {
    let err = apply_filters("blur", &[0.0], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("rayon invalide"));
}

#[wasm_bindgen_test]
fn non_integer_radius_is_rejected() {
    let err = apply_filters("blur", &[2.5], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("rayon invalide"));
}

#[wasm_bindgen_test]
fn invert_red_gives_cyan() {
    let out = apply_filters("invert", &[0.0], &red_2px(), 2, 1).unwrap();
    assert_eq!(&out[..4], &[0, 255, 255, 255]);
}

#[wasm_bindgen_test]
fn pixelate_1_leaves_uniform_unchanged() {
    let out = apply_filters("pixelate", &[1.0], &red_2px(), 2, 1).unwrap();
    assert_eq!(out, red_2px());
}

#[wasm_bindgen_test]
fn blur_large_radius_flattens_to_average() {
    // r=10 >> taille 2 : tout le monde converge vers la moyenne du rouge
    let out = apply_filters("blur", &[10.0], &red_2px(), 2, 1).unwrap();
    assert_eq!(out, vec![255, 0, 0, 255, 255, 0, 0, 255]);
}

#[wasm_bindgen_test]
fn sobel_uniform_gives_black_with_alpha() {
    let out = apply_filters("sobel", &[40.0], &red_2px(), 2, 1).unwrap();
    assert_eq!(out, vec![0, 0, 0, 255, 0, 0, 0, 255]);
}

#[wasm_bindgen_test]
fn unknown_filter_is_rejected_with_message() {
    let err = apply_filters("zoom", &[0.0], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("filtre inconnu"));
}

#[wasm_bindgen_test]
fn empty_filter_chain_preserves_input() {
    let input = red_2px();
    let output = apply_filters("", &[], &input, 2, 1).unwrap();
    assert_eq!(output, input);
}

#[wasm_bindgen_test]
fn filter_chain_rejects_mismatched_parameters() {
    let err = apply_filters("invert,sobel", &[0.0], &red_2px(), 2, 1).unwrap_err();
    assert!(err.as_string().unwrap().contains("paramètres"));
}

#[wasm_bindgen_test]
fn filter_chain_applies_filters_in_order() {
    let values = [0, 40, 100, 30, 220, 10, 180, 70, 250];
    let input: Vec<u8> = values
        .into_iter()
        .flat_map(|value| [value, value, value, 255])
        .collect();

    let pixelate_then_sobel = apply_filters("pixelate,sobel", &[2.0, 0.0], &input, 3, 3).unwrap();
    let sobel_then_pixelate = apply_filters("sobel,pixelate", &[0.0, 2.0], &input, 3, 3).unwrap();

    assert_ne!(pixelate_then_sobel, sobel_then_pixelate);
}
