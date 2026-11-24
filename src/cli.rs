use crate::filters::{self, Param, ParamKind};

const INPUT_DIR: &str = "input";

#[derive(Debug)]
pub struct Args {
    pub filter: String,
    pub path: String,
    pub threshold: f32,
    pub block_size: u32,
    pub radius: u32,
}

impl Args {
    fn new(filter: String, path: &str, threshold: f32, block_size: u32, radius: u32) -> Self {
        Self {
            filter,
            path: path.to_string(),
            threshold,
            block_size,
            radius,
        }
    }

    fn defaults(path: &str) -> Self {
        Self::new(
            filters::DEFAULT_FILTER.to_string(),
            path,
            filters::DEFAULT_THRESHOLD,
            filters::DEFAULT_BLOCK_SIZE,
            filters::DEFAULT_RADIUS,
        )
    }
}

pub fn print_usage() {
    eprintln!(
        "ℹ️  Utilisation :\n    \
         cargo run -- [filtre] [chemin] [param]\n        \
         filtres : {list} (défaut : {default_filter})\n        \
         chemin  : un fichier ou un dossier (défaut : {default_input})\n        \
         param   : optionnel, dépend du filtre —\n            \
         sobel : seuil de contour (nombre ≥ 0, défaut : {default_threshold})\n            \
         pixelate : taille de bloc (entier ≥ 1, défaut : {default_block_size})\n        \
         Exemples :\n        \
         cargo run -- invert input/suzette.jpg\n        \
         cargo run -- input/suzette.jpg (filtre {default_filter} par défaut)\n        \
         cargo run -- sobel input/suzette.jpg 50 (magnitude de 50)",
        list = filters::FILTERS.join(" | "),
        default_filter = filters::DEFAULT_FILTER,
        default_input = INPUT_DIR,
        default_block_size = filters::DEFAULT_BLOCK_SIZE,
        default_threshold = filters::DEFAULT_THRESHOLD,
    );
}

/// Parse les arguments de la ligne de commande
pub fn parse_args(args: &[String]) -> Result<Args, String> {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
        args.get(3).map(String::as_str),
    ) {
        // `cargo run` : tout par défaut
        (None, None, None) => Ok(Args::defaults(INPUT_DIR)),

        // `cargo run -- <filtre> [chemin] [param]` :
        // filtre et chemin explicites, param optionnel
        (Some(f), path, param) if filters::is_valid(f) => {
            let mut args = Args::defaults(path.unwrap_or(INPUT_DIR));
            args.filter = f.to_string();

            // Le 3e arg, s'il existe, est LE paramètre du filtre
            if let Some(v) = param {
                match parse_param(f, v)? {
                    Param::Threshold(t) => args.threshold = t,
                    Param::BlockSize(b) => args.block_size = b,
                    Param::Radius(r) => args.radius = r,
                }
            }

            Ok(args)
        }

        // `cargo run -- <chemin>` : filtre par défaut
        (Some(p), None, None) => Ok(Args::defaults(p)),

        _ => Err("Arguments invalides.".to_string()),
    }
}

/// Parse le paramètre attendu par le filtre donné
fn parse_param(filter: &str, value: &str) -> Result<Param, String> {
    // Quel genre de paramètre ce filtre attend-il ?
    let kind = filters::param_kind(filter)
        .ok_or_else(|| format!("le filtre '{filter}' n'accepte pas de paramètre"))?;

    // … et on parse selon son genre
    match kind {
        ParamKind::Threshold => parse_threshold(value).map(Param::Threshold),
        ParamKind::BlockSize => parse_u32(value, "taille de bloc").map(Param::BlockSize),
        ParamKind::Radius => parse_u32(value, "rayon du flou").map(Param::Radius),
    }
}

/// Parse le seuil envoyé
fn parse_threshold(s: &str) -> Result<f32, String> {
    s.parse::<f32>()
        .ok()
        .filter(|t| *t >= 0.0)
        .ok_or_else(|| format!("Seuil invalide : '{s}' (nombre ≥ 0 attendu)"))
}

/// Parse les entiers
fn parse_u32(s: &str, name: &str) -> Result<u32, String> {
    s.parse::<u32>()
        .ok()
        .filter(|v| *v >= 1)
        .ok_or_else(|| format!("{name} invalide : '{s}' (entier ≥ 1 attendu)"))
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
        assert_eq!(args.threshold, filters::DEFAULT_THRESHOLD);
        assert_eq!(args.block_size, filters::DEFAULT_BLOCK_SIZE);
        assert_eq!(args.radius, filters::DEFAULT_RADIUS);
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
        // les autres paramètres restent aux défauts
        assert_eq!(args.block_size, filters::DEFAULT_BLOCK_SIZE);
        assert_eq!(args.radius, filters::DEFAULT_RADIUS);
    }

    #[test]
    fn filter_with_block_size() {
        let args = parse_args(&args_from(&["pixelate", "input/", "16"])).unwrap();
        assert_eq!(args.filter, "pixelate");
        assert_eq!(args.block_size, 16);
        assert_eq!(args.threshold, filters::DEFAULT_THRESHOLD);
    }

    #[test]
    fn filter_with_radius() {
        let args = parse_args(&args_from(&["blur", "input/", "12"])).unwrap();
        assert_eq!(args.filter, "blur");
        assert_eq!(args.radius, 12);
        assert_eq!(args.threshold, filters::DEFAULT_THRESHOLD);
    }

    #[test]
    fn param_on_wrong_filter_is_rejected() {
        // pixelate n'accepte pas un seuil de contour
        assert!(parse_args(&args_from(&["pixelate", "input/", "0.5"])).is_err());
        // blur n'accepte pas un seuil de contour
        assert!(parse_args(&args_from(&["blur", "input/", "0.5"])).is_err());
    }

    #[test]
    fn block_size_must_be_positive_integer() {
        assert!(parse_args(&args_from(&["pixelate", "input/", "0"])).is_err());
        assert!(parse_args(&args_from(&["pixelate", "input/", "abc"])).is_err());
        assert!(parse_args(&args_from(&["pixelate", "input/", "2.5"])).is_err());
    }

    #[test]
    fn radius_must_be_positive_integer() {
        assert!(parse_args(&args_from(&["blur", "input/", "0"])).is_err());
        assert!(parse_args(&args_from(&["blur", "input/", "abc"])).is_err());
        assert!(parse_args(&args_from(&["blur", "input/", "2.5"])).is_err());
    }

    #[test]
    fn unknown_filter_is_rejected() {
        let err = parse_args(&args_from(&["unknown", "input/"])).unwrap_err();
        assert!(err.contains("invalides"));
    }

    #[test]
    fn threshold_on_simple_filter_is_rejected() {
        let err = parse_args(&args_from(&["gray", "input/", "40"])).unwrap_err();
        assert!(err.contains("n'accepte pas de paramètre"));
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
