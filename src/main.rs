mod batch;
mod cli;
mod filters;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args = cli::parse_args(&args);

    let inputs = batch::collect_inputs(&args.path);
    if inputs.is_empty() {
        eprintln!("⚠️  Aucune image à traiter dans '{}'.", args.path);
        std::process::exit(1);
    }

    let failed = batch::run_batch(&args.filter, &inputs);
    if failed > 0 {
        eprintln!("⚠️  {failed} fichier(s) en échec sur {}.", inputs.len());
        std::process::exit(2);
    }

    println!("✅ Lot terminé.");
}
