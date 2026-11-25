mod batch;
mod cli;
mod filters;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let args = match cli::parse_args(&args) {
        Ok(args) => args,
        Err(msg) => {
            eprintln!("❌ {msg}");
            cli::print_usage();
            std::process::exit(1);
        }
    };

    let inputs = match batch::collect_inputs(&args.path) {
        Ok(inputs) if !inputs.is_empty() => inputs,
        Ok(_) => {
            eprintln!("⚠️  Aucune image à traiter dans '{}'.", args.path);
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("❌ {e}");
            cli::print_usage();
            std::process::exit(1);
        }
    };

    let opts = filters::FilterOptions {
        threshold: args.threshold,
        block_size: args.block_size,
        radius: args.radius,
    };

    let failed = batch::run_batch(&args.filter, &opts, &inputs);
    if failed > 0 {
        eprintln!("⚠️  {failed} fichier(s) en échec sur {}.", inputs.len());
        std::process::exit(2);
    }

    println!("✅ Lot terminé.");
}
