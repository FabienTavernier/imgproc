use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat};

const INPUT_DIR: &str = "input";
const OUTPUT_DIR: &str = "output";

const FILTER: &str = "gray";

fn main() {
    /*
     * Utilisations
     *
     * Mode 1 : fichier passé en argument → `cargo run -- ~/Images/image.png`
     * Mode 2 : sans argument → tout le contenu de `./input`
     */
    match std::env::args().nth(1) {
        Some(input) => {
            if let Err(e) = process_file(&input) {
                eprintln!("❌ Erreur sur '{input}' : {e}");
                std::process::exit(1);
            }
        }
        None => process_directory(INPUT_DIR),
    }
}

fn process_directory(dir: &str) {
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|e| {
            eprintln!(
                "❌ Impossible de lire le dossier '{dir}' : {e}\n\
                 ℹ️ Créez un dossier 'input/' avec vos images, ou passez un fichier en argument :\n  \
                 cargo run -- chemin/vers/image.png"
            );
            std::process::exit(1);
        });

    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();

    if files.is_empty() {
        eprintln!("⚠️ Le dossier '{dir}' ne contient aucune image.");
        std::process::exit(1);
    }

    println!(
        "ℹ️ Traitement de {} fichier(s) depuis '{dir}/'…",
        files.len()
    );

    // Chaque fichier est traité indépendamment :
    // une erreur ne bloque pas le lot
    for path in &files {
        let path_str = path.to_string_lossy();
        if let Err(e) = process_file(&path_str) {
            eprintln!("⚠️ Ignoré '{path_str}' : {e}");
        }
    }
}

fn process_file(input: &str) -> Result<(), Box<dyn std::error::Error>> {
    let format =
        ImageFormat::from_path(input).map_err(|_| "extension de fichier inconnue".to_string())?;

    // On vérifie que le format est géré avant de bosser
    if !supports_alpha(format) && format != ImageFormat::Jpeg {
        return Err(format!("format de sortie non géré ({:?})", format).into());
    }

    let mut img = image::open(input)?.to_rgba8();

    let (width, height) = img.dimensions();
    println!("{input} : {width} x {height} pixels…");

    match FILTER {
        "gray" => apply_grayscale(&mut img),
        "invert" => apply_invert(&mut img),
        _ => unreachable!("Filtre inconnu"),
    }

    std::fs::create_dir_all(OUTPUT_DIR)?;

    let output = output_path(input);

    if supports_alpha(format) {
        img.save(&output)?;
    } else {
        // Pour les formats ne supportant pas la transparence → on re-convertit en RGB
        DynamicImage::ImageRgba8(img).to_rgb8().save(&output)?;
    }

    println!("✅ {output}");
    Ok(())
}

fn apply_grayscale(img: &mut image::ImageBuffer<image::Rgba<u8>, Vec<u8>>) {
    for pixel in img.pixels_mut() {
        let r = pixel[0] as f32;
        let g = pixel[1] as f32;
        let b = pixel[2] as f32;

        // https://fr.wikipedia.org/wiki/Niveau_de_gris#:~:text=recommandation%20709
        let gray = (0.2126 * r + 0.7152 * g + 0.0722 * b).round() as u8;

        pixel[0] = gray;
        pixel[1] = gray;
        pixel[2] = gray;
    }
}

fn apply_invert(img: &mut image::ImageBuffer<image::Rgba<u8>, Vec<u8>>) {
    for pixel in img.pixels_mut() {
        pixel[0] = 255 - pixel[0];
        pixel[1] = 255 - pixel[1];
        pixel[2] = 255 - pixel[2];
    }
}

fn output_path(input: &str) -> String {
    let path = Path::new(input);

    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();

    format!("{OUTPUT_DIR}/{stem}_{FILTER}.{ext}")
}

fn supports_alpha(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Png | ImageFormat::WebP | ImageFormat::Tga
    )
}
