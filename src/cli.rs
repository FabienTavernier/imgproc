use crate::filters;

const INPUT_DIR: &str = "input";

pub struct Args {
    pub(crate) filter: String,
    pub(crate) path: String,
    pub(crate) threshold: f32,
}
pub fn print_usage() {
    eprintln!(
        "ℹ️  Utilisation :\n    \
         cargo run -- [filtre] [chemin] [seuil]\n        \
         filtres : {list} (défaut : {default})\n        \
         chemin  : un fichier ou un dossier (défaut : ./input/)\n        \
         seuil   : accepté uniquement par {threshold_filters} (défaut : 0)\n    \
         Exemples :\n        \
         cargo run -- invert input/suzette.jpg\n        \
         cargo run -- input/suzette.jpg (filtre {default} par défaut)\n        \
         cargo run -- sobel input/suzette.jpg 50 (magnitude de 50)",
        list = filters::FILTERS.join(" | "),
        default = filters::DEFAULT_FILTER,
        threshold_filters = filters::THRESHOLD_FILTERS.join(", ")
    );
}

pub fn parse_args(args: &[String]) -> Args {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
        args.get(3).map(String::as_str),
    ) {
        // `cargo run` : tout par défaut
        (None, None, None) => Args {
            filter: filters::DEFAULT_FILTER.to_string(),
            path: INPUT_DIR.to_string(),
            threshold: 0.0,
        },
        // `cargo run -- gray input/suzette.jpg` :
        // filtre et chemin explicites avec ou sans option
        (Some(f), path, threshold) if filters::is_valid(f) => {
            let threshold = match (threshold, f) {
                // si on a un seuil et le bon filtre, on gère threshold
                (Some(t), _) if filters::supports_threshold(f) => parse_threshold(t),
                // si on a un seuil mais pas le bon filtre, erreur
                (Some(_), _) => {
                    eprintln!("❌ Ce filtre n'accepte pas de seuil.");
                    print_usage();
                    std::process::exit(1);
                }
                // si pas de seuil, on le définit à 0
                (None, _) => 0.0,
            };

            Args {
                filter: f.to_string(),
                path: path.unwrap_or(INPUT_DIR).to_string(),
                threshold,
            }
        }
        // `cargo run -- input/suzette.jpg` : pas de filtre, c'est un chemin
        (Some(p), None, None) => Args {
            filter: filters::DEFAULT_FILTER.to_string(),
            path: p.to_string(),
            threshold: 0.0,
        },
        _ => {
            eprintln!("❌ Arguments invalides.");
            print_usage();
            std::process::exit(1);
        }
    }
}

fn parse_threshold(s: &str) -> f32 {
    match s.parse::<f32>() {
        Ok(t) if t >= 0.0 => t,
        _ => {
            eprintln!("❌ Seuil invalide : '{s}' (nombre ≥ 0 attendu)");
            print_usage();
            std::process::exit(1);
        }
    }
}
