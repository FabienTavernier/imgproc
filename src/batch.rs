use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat};

use crate::filters::{self, FilterOptions, Img};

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
            Ok(output) => {
                println!("    ✅ {output}");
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
) -> Result<String, Box<dyn std::error::Error>> {
    let format =
        ImageFormat::from_path(input).map_err(|_| "extension de fichier inconnue".to_string())?;

    // On vérifie que le format est géré avant de bosser
    let mode =
        output_mode(format).ok_or_else(|| format!("format de sortie non géré ({:?})", format))?;

    let mut img: Img = image::open(input)?.to_rgba8();

    filters::apply(filter, &mut img, opts);

    let output = output_path(input, filter);

    match mode {
        OutputMode::Rgba => img.save(&output)?,
        OutputMode::Rgb => DynamicImage::ImageRgba8(img).to_rgb8().save(&output)?,
    }

    Ok(output)
}

fn output_path(path: &Path, filter: &str) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();

    format!("{OUTPUT_DIR}/{stem}_{filter}.{ext}")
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

    #[test]
    fn output_path_combines_stem_filter_and_ext() {
        let path = Path::new("input/suzette.jpg");
        assert_eq!(output_path(path, "sobel"), "output/suzette_sobel.jpg");
    }

    #[test]
    fn output_path_preserves_extension_case() {
        let path = Path::new("input/photo.JPG");
        assert_eq!(output_path(path, "gray"), "output/photo_gray.JPG");
    }

    #[test]
    fn output_path_without_extension() {
        let path = Path::new("input/no-extension");
        assert_eq!(output_path(path, "invert"), "output/no-extension_invert.");
    }

    #[test]
    fn output_path_handles_deep_paths() {
        let path = Path::new("/voyage/en/Italie.png");
        assert_eq!(output_path(path, "gray"), "output/Italie_gray.png");
    }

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
    }
}
