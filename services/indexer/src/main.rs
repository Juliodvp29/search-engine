mod index;
mod tokenizer;

use clap::Parser;
use std::fs;

#[derive(Parser)]
#[command(name = "indexer")]
#[command(about = "Builds inverted index from crawled pages")]
struct Args {
    #[arg(long, default_value = "../../data/pages.json")]
    input: String,

    #[arg(long, default_value = "../../data/index.json")]
    output: String,
}

fn main() {
    let args = Args::parse();

    println!("Reading pages from {}...", args.input);

    let raw = fs::read_to_string(&args.input).expect("Could not read pages.json");
    let pages: Vec<index::Page> = serde_json::from_str(&raw).expect("Error parsing pages.json");

    println!("Loaded pages: {}", pages.len());

    let inverted_index = index::build(&pages);

    println!("Indexed tokens: {}", inverted_index.len());

    let json = serde_json::to_string_pretty(&inverted_index).expect("Error serializing index");

    fs::write(&args.output, json).expect("Error saving index.json");

    println!("Index saved to {}", args.output);
}
