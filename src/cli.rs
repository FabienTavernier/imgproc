use crate::filters;

const INPUT_DIR: &str = "input";

pub struct Args {
    pub(crate) filter: String,
    pub(crate) path: String,
}

pub fn print_usage() {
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

pub fn parse_args(args: &[String]) -> Args {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
    ) {
        // `cargo run` : tout par défaut
        (None, None) => Args {
            filter: filters::DEFAULT_FILTER.to_string(),
            path: INPUT_DIR.to_string(),
        },
        // `cargo run -- gray input/suzette.jpg` : filtre et chemin explicites
        (Some(f), path) if filters::is_valid(f) => Args {
            filter: f.to_string(),
            path: path.unwrap_or(INPUT_DIR).to_string(),
        },
        // `cargo run -- input/suzette.jpg` : pas de filtre, c'est un chemin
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
