use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat};

use crate::filters::Img;

mod filters;

const INPUT_DIR: &str = "input";
const OUTPUT_DIR: &str = "output";

struct Args {
    filter: String,
    path: String,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args = parse_args(&args);

    let inputs = collect_inputs(&args.path);
    if inputs.is_empty() {
        eprintln!("⚠️  Aucune image à traiter dans '{}'.", args.path);
        std::process::exit(1);
    }

    let failed = run_batch(&args.filter, &inputs);
    if failed > 0 {
        eprintln!("⚠️  {failed} fichier(s) en échec sur {}.", inputs.len());
        std::process::exit(2);
    }

    println!("✅ Lot terminé.");
}

fn print_usage() {
    eprintln!(
        "ℹ️  Utilisation :\n    \
         cargo run -- [filtre] [chemin]\n        \
         filtres : {list} (défaut : {default})\n        \
         chemin  : un fichier ou un dossier (défaut : ./input/)\n    \
         Exemples :\n        \
         cargo run -- invert input/suzette.jpg\n        \
         cargo run -- input/suzette.jpg (filtre {default} par défaut)",
        list = filters::FILTERS.join(" | "),
        default = filters::DEFAULT_FILTER
    );
}

fn parse_args(args: &[String]) -> Args {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
    ) {
        (Some(f), path) if filters::is_valid(f) => Args {
            filter: f.to_string(),
            path: path.unwrap_or(INPUT_DIR).to_string(),
        },
        (Some(p), None) => Args {
            filter: filters::DEFAULT_FILTER.to_string(),
            path: p.to_string(),
        },
        _ => {
            eprintln!("❌ Arguments invalides.");
            print_usage();
            std::process::exit(1);
        }
    }
}

fn collect_inputs(path: &str) -> Vec<PathBuf> {
    let path = Path::new(path);
    if path.is_file() {
        // Si c'est un fichier, on le retourne
        return vec![path.to_path_buf()];
    }

    match std::fs::read_dir(path) {
        Ok(entries) => {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|p| p.is_file())
                .collect();

            files.sort();

            files
        }
        Err(e) => {
            eprintln!(
                "❌ Impossible de lire le dossier '{}' : {e}",
                path.display()
            );
            std::process::exit(1);
        }
    }
}

fn run_batch(filter: &str, inputs: &[PathBuf]) -> usize {
    println!(
        "ℹ️  Filtre '{filter}' — {count} fichier(s) à traiter",
        count = inputs.len()
    );

    let mut ok = 0;

    for input in inputs {
        match process_file(input, filter) {
            Ok(output) => {
                println!("    ✅ {output}");
                ok += 1;
            }
            Err(e) => eprintln!("    ⚠️  Ignoré '{}' : {e}", input.display()),
        }
    }

    inputs.len() - ok
}

fn process_file(input: &Path, filter: &str) -> Result<String, Box<dyn std::error::Error>> {
    let format =
        ImageFormat::from_path(input).map_err(|_| "extension de fichier inconnue".to_string())?;

    // On vérifie que le format est géré avant de bosser
    if !supports_alpha(format) && format != ImageFormat::Jpeg {
        return Err(format!("format de sortie non géré ({:?})", format).into());
    }

    let mut img: Img = image::open(input)?.to_rgba8();

    filters::apply(filter, &mut img);

    std::fs::create_dir_all(OUTPUT_DIR)?;

    let output = output_path(input, filter);

    if supports_alpha(format) {
        img.save(&output)?;
    } else {
        // Pour les formats ne supportant pas la transparence → on re-convertit en RGB
        DynamicImage::ImageRgba8(img).to_rgb8().save(&output)?;
    }

    Ok(output)
}

fn output_path(path: &Path, filter: &str) -> String {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = path.extension().unwrap_or_default().to_string_lossy();

    format!("{OUTPUT_DIR}/{stem}_{filter}.{ext}")
}

fn supports_alpha(format: ImageFormat) -> bool {
    matches!(
        format,
        ImageFormat::Png | ImageFormat::WebP | ImageFormat::Tga
    )
}
