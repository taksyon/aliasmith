//! main.rs
//! aliasmith - an alias suggestor
//! other possible names... aliasuggest
use clap::Parser;

/// Suggests shell aliases from your command history
#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t = 3)]
    min_count: usize,
    #[arg(long)]
    hist_file: String,
}

fn main() {
    let args = Args::parse();
    println!("min count: {}", args.min_count);
}
