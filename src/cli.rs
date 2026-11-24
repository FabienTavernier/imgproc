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

pub fn parse_args(args: &[String]) -> Result<Args, String> {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
        args.get(3).map(String::as_str),
    ) {
        // `cargo run` : tout par défaut
        (None, None, None) => Ok(Args {
            filter: filters::DEFAULT_FILTER.to_string(),
            path: INPUT_DIR.to_string(),
            threshold: 0.0,
        }),

        // `cargo run -- <filtre> [chemin] [seuil]` :
        // filtre et chemin explicites avec ou sans option
        (Some(f), path, threshold) if filters::is_valid(f) => {
            let threshold = match (threshold, f) {
                // si on a un seuil et le bon filtre, on gère threshold
                (Some(t), _) if filters::supports_threshold(f) => parse_threshold(t)?,
                // si on a un seuil mais pas le bon filtre, erreur
                (Some(_), _) => {
                    return Err("Ce filtre n'accepte pas de seuil.".to_string());
                }
                // si pas de seuil, on le définit à 0
                (None, _) => 0.0,
            };

            Ok(Args {
                filter: f.to_string(),
                path: path.unwrap_or(INPUT_DIR).to_string(),
                threshold,
            })
        }

        // `cargo run -- <chemin>` : filtre par défaut
        (Some(p), None, None) => Ok(Args {
            filter: filters::DEFAULT_FILTER.to_string(),
            path: p.to_string(),
            threshold: 0.0,
        }),

        _ => Err("Arguments invalides.".to_string()),
    }
}

fn parse_threshold(s: &str) -> Result<f32, String> {
    s.parse::<f32>()
        .ok()
        .filter(|t| *t >= 0.0)
        .ok_or_else(|| format!("Seuil invalide : '{s}' (nombre ≥ 0 attendu)"))
}
