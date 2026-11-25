use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use image::{DynamicImage, ImageFormat};

use crate::filters::{self, FilterOptions, Img, ParamKind};

const OUTPUT_DIR: &str = "output";
const SUPPORTED_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "tga"];

pub fn collect_inputs(path: &str) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let path = Path::new(path);
    if path.is_file() {
        // Si c'est un fichier, on le retourne
        return Ok(vec![path.to_path_buf()]);
    }

    match std::fs::read_dir(path) {
        Ok(entries) => {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|p| p.is_file())
                .filter(|p| has_supported_extension(p))
                .collect();

            files.sort();

            Ok(files)
        }
        Err(e) => Err(format!("impossible de lire le dossier '{}' : {e}", path.display()).into()),
    }
}

pub fn run_batch(filter: &str, opts: &FilterOptions, inputs: &[PathBuf]) -> usize {
    println!(
        "ℹ️  Filtre '{filter}' — {count} fichier(s) à traiter",
        count = inputs.len()
    );

    if let Err(e) = std::fs::create_dir_all(OUTPUT_DIR) {
        eprintln!("❌ Impossible de créer le dossier '{OUTPUT_DIR}' : {e}");
        return inputs.len(); // tout le lot échoue
    }

    let mut ok = 0;

    for input in inputs {
        match process_file(input, filter, opts) {
            Ok((output, filter_time, total_time)) => {
                println!(
                    "    ✅ {output} — filtre {:.1} ms, pipeline {:.1} ms",
                    filter_time.as_secs_f64() * 1000.0,
                    total_time.as_secs_f64() * 1000.0,
                );
                ok += 1;
            }
            Err(e) => eprintln!("    ⚠️  Ignoré '{}' : {e}", input.display()),
        }
    }

    inputs.len() - ok
}

fn has_supported_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn process_file(
    input: &Path,
    filter: &str,
    opts: &FilterOptions,
) -> Result<(String, std::time::Duration, std::time::Duration), Box<dyn std::error::Error>> {
    // Chrono pour le traitement
    let pipeline_start = Instant::now();

    let format =
        ImageFormat::from_path(input).map_err(|_| "extension de fichier inconnue".to_string())?;

    // Une seule décision, tôt : géré ou pas, et comment encoder
    let mode =
        output_mode(format).ok_or_else(|| format!("format de sortie non géré ({:?})", format))?;

    let mut img: Img = image::open(input)?.to_rgba8();

    // Chrono dédié au filtre seul
    let filter_start = Instant::now();
    filters::apply(filter, &mut img, opts);
    let filter_duration = filter_start.elapsed();

    std::fs::create_dir_all(OUTPUT_DIR)?;

    let param_suffix = param_suffix(filter, opts);
    let output = output_path(input, filter, Some(&param_suffix));

    match mode {
        OutputMode::Rgba => img.save(&output)?,
        OutputMode::Rgb => DynamicImage::ImageRgba8(img).to_rgb8().save(&output)?,
    }

    Ok((output, filter_duration, pipeline_start.elapsed()))
}

/// Suffixe du paramètre du filtre, formaté pour un nom de fichier
/// ("" si le filtre n'accepte pas de paramètre)
fn param_suffix(filter: &str, opts: &FilterOptions) -> String {
    match filters::param_kind(filter) {
        Some(ParamKind::Threshold) => fmt_f32(opts.threshold),
        Some(ParamKind::BlockSize) => opts.block_size.to_string(),
        Some(ParamKind::Radius) => opts.radius.to_string(),
        None => String::new(),
    }
}

/// Formate un f32 sans zéros ni point superflus : 40.0 → "40", 40.5 → "40.5"
fn fmt_f32(v: f32) -> String {
    format!("{v:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

fn output_path(path: &Path, filter: &str, param: Option<&str>) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();

    match param {
        Some(p) if !p.is_empty() => format!("{OUTPUT_DIR}/{stem}_{filter}_{p}.{ext}"),
        _ => format!("{OUTPUT_DIR}/{stem}_{filter}.{ext}"),
    }
}

// Encodage selon format de destination
enum OutputMode {
    // Le format supporte la transparence → encoder tel quel
    Rgba,
    // Le format ignore l'alpha → reconvertir en RGB avant encodage
    Rgb,
}

// Formats de sortie gérés, et comment les encoder
fn output_mode(format: ImageFormat) -> Option<OutputMode> {
    match format {
        ImageFormat::Png | ImageFormat::WebP | ImageFormat::Tga => Some(OutputMode::Rgba),
        ImageFormat::Jpeg => Some(OutputMode::Rgb),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageFormat;

    // ---- output_path : fabrication du nom de sortie ----

    #[test]
    fn output_path_combines_stem_filter_and_ext() {
        let path = Path::new("input/suzette.jpg");
        assert_eq!(
            output_path(path, "sobel", Some("")),
            "output/suzette_sobel.jpg"
        );
    }

    #[test]
    fn output_path_with_param() {
        let path = Path::new("input/suzette.jpg");
        assert_eq!(
            output_path(path, "sobel", Some("40")),
            "output/suzette_sobel_40.jpg"
        );
    }

    #[test]
    fn output_path_with_decimal_param() {
        let path = Path::new("input/suzette.jpg");
        assert_eq!(
            output_path(path, "sobel", Some("40.5")),
            "output/suzette_sobel_40.5.jpg"
        );
    }

    #[test]
    fn output_path_preserves_extension_case() {
        let path = Path::new("input/photo.JPG");
        assert_eq!(output_path(path, "gray", Some("")), "output/photo_gray.JPG");
        assert_eq!(
            output_path(path, "sobel", Some("40")),
            "output/photo_sobel_40.JPG"
        );
    }

    #[test]
    fn output_path_without_extension() {
        // Bug documenté : le point orphelin d'un document sans extension
        let path = Path::new("input/no-extension");
        assert_eq!(
            output_path(path, "invert", Some("")),
            "output/no-extension_invert."
        );
        assert_eq!(
            output_path(path, "invert", Some("7")),
            "output/no-extension_invert_7."
        );
    }

    #[test]
    fn output_path_handles_deep_paths() {
        let path = Path::new("/voyage/en/Italie.png");
        assert_eq!(
            output_path(path, "gray", Some("")),
            "output/Italie_gray.png"
        );
        assert_eq!(
            output_path(path, "pixelate", Some("16")),
            "output/Italie_pixelate_16.png"
        );
    }

    // ---- fmt_f32 : formatage du seuil pour nom de fichier ----

    #[test]
    fn fmt_f32_trims_useless_zeros() {
        assert_eq!(fmt_f32(0.0), "0");
        assert_eq!(fmt_f32(40.0), "40");
        assert_eq!(fmt_f32(40.5), "40.5");
        assert_eq!(fmt_f32(0.25), "0.25");
        assert_eq!(fmt_f32(100.0), "100");
        assert_eq!(fmt_f32(33.333), "33.333");
    }

    // ---- param_suffix : quel suffixe pour quel filtre ----

    #[test]
    fn param_suffix_matches_filter_kind() {
        let opts = FilterOptions {
            threshold: 80.0,
            block_size: 16,
            radius: 4,
        };

        assert_eq!(param_suffix("sobel", &opts), "80");
        assert_eq!(param_suffix("pixelate", &opts), "16");
        assert_eq!(param_suffix("blur", &opts), "4");
        assert_eq!(param_suffix("gray", &opts), "");
        assert_eq!(param_suffix("invert", &opts), "");
    }

    // ---- output_mode : quelle stratégie d'encodage ----

    #[test]
    fn output_mode_table() {
        assert!(matches!(
            output_mode(ImageFormat::Png),
            Some(OutputMode::Rgba)
        ));
        assert!(matches!(
            output_mode(ImageFormat::WebP),
            Some(OutputMode::Rgba)
        ));
        assert!(matches!(
            output_mode(ImageFormat::Tga),
            Some(OutputMode::Rgba)
        ));
        assert!(matches!(
            output_mode(ImageFormat::Jpeg),
            Some(OutputMode::Rgb)
        ));
        assert!(output_mode(ImageFormat::Gif).is_none());
        assert!(output_mode(ImageFormat::Bmp).is_none());
    }
}
