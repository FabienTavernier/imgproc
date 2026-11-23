use std::path::Path;

use image::{DynamicImage, ImageFormat};

fn main() {
    let input = "input/suzette.jpg";
    let output = output_path(input);

    let mut img = image::open(input)
        .unwrap_or_else(|e| panic!("Impossible de charger '{input}' : {e}"))
        .to_rgba8();

    let (width, height) = img.dimensions();
    println!("{input} : {width} x {height} pixels à traiter");

    // Pour chaque pixel, on transforme en niveau de gris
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

    // Création du dossier de sortie s'il n'existe pas
    std::fs::create_dir_all("output").expect("Impossible de créer le dossier output/");

    let format = ImageFormat::from_path(input).expect("Extension du fichier inconnue");

    if supports_alpha(format) {
        img.save(&output)
            .unwrap_or_else(|e| panic!("Impossible de sauvegarder le {:?} : {e}", format));
    } else {
        // Pour les formats ne supportant pas la transparence → on re-convertit en RGB
        DynamicImage::ImageRgba8(img)
            .to_rgb8()
            .save(&output)
            .unwrap_or_else(|e| panic!("Impossible de sauvegarder le {:?} : {e}", format));
    }

    println!("Image générée avec succès : {output}");
}

fn output_path(input: &str) -> String {
    let path = Path::new(input);

    let stem = path.file_stem().unwrap().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();

    format!("output/{stem}_gray.{ext}")
}

fn supports_alpha(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Png | ImageFormat::WebP | ImageFormat::Tga
    )
}
