use crate::filters;

const INPUT_DIR: &str = "input";

#[derive(Debug)]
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args_from(list: &[&str]) -> Vec<String> {
        std::iter::once("imgproc".to_string()) // argv[0], comme en vrai
            .chain(list.iter().map(|s| s.to_string()))
            .collect()
    }

    #[test]
    fn no_args_gives_defaults() {
        let args = parse_args(&args_from(&[])).unwrap();
        assert_eq!(args.filter, filters::DEFAULT_FILTER);
        assert_eq!(args.path, INPUT_DIR);
        assert_eq!(args.threshold, 0.0);
    }

    #[test]
    fn filter_only_uses_default_path() {
        let args = parse_args(&args_from(&["invert"])).unwrap();
        assert_eq!(args.filter, "invert");
        assert_eq!(args.path, INPUT_DIR);
    }

    #[test]
    fn path_only_uses_default_filter() {
        let args = parse_args(&args_from(&["input/suzette.jpg"])).unwrap();
        assert_eq!(args.filter, filters::DEFAULT_FILTER);
        assert_eq!(args.path, "input/suzette.jpg");
    }

    #[test]
    fn filter_with_path_and_threshold() {
        let args = parse_args(&args_from(&["sobel", "input/", "40"])).unwrap();
        assert_eq!(args.filter, "sobel");
        assert_eq!(args.threshold, 40.0);
    }

    #[test]
    fn unknown_filter_is_rejected() {
        let err = parse_args(&args_from(&["unknown", "input/"])).unwrap_err();
        assert!(err.contains("invalides"));
    }

    #[test]
    fn threshold_on_simple_filter_is_rejected() {
        let err = parse_args(&args_from(&["gray", "input/", "40"])).unwrap_err();
        assert!(err.contains("seuil"));
    }

    #[test]
    fn negative_or_non_numeric_threshold_is_rejected() {
        assert!(parse_args(&args_from(&["sobel", "input/", "-5"])).is_err());
        assert!(parse_args(&args_from(&["sobel", "input/", "abc"])).is_err());
    }

    #[test]
    fn too_many_args_is_rejected() {
        assert!(parse_args(&args_from(&["gray", "input/", "1", "2"])).is_err());
    }
}
