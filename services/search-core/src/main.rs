mod ranking;
mod searcher;

use clap::Parser;
use std::collections::HashMap;
use std::fs;

#[derive(Parser)]
#[command(name = "search-core")]
#[command(about = "Search engine with TF-IDF ranking")]
struct Args {
    #[arg(long)]
    query: String,

    #[arg(long, default_value = "../../data/pages.json")]
    pages: String,

    #[arg(long, default_value = "../../data/index.json")]
    index: String,

    #[arg(long, default_value_t = 5)]
    top: usize,
}

fn tokenize_query(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .filter(|w| w.len() > 2)
        .map(|w| w.to_string())
        .collect()
}

fn main() {
    let args = Args::parse();

    // Load pages
    let pages_raw = fs::read_to_string(&args.pages).expect("Could not read pages.json");
    let pages: Vec<serde_json::Value> =
        serde_json::from_str(&pages_raw).expect("Error parsing pages.json");

    // Load index
    let index_raw = fs::read_to_string(&args.index).expect("Could not read index.json");
    let index: HashMap<String, Vec<usize>> =
        serde_json::from_str(&index_raw).expect("Error parsing index.json");

    // Tokenize query
    let tokens = tokenize_query(&args.query);
    println!("\nSearching: \"{}\"", args.query);
    println!("Tokens: {:?}\n", tokens);

    // Search candidates
    let candidates = searcher::search(&tokens, &index);

    if candidates.is_empty() {
        println!("No results found.");
        return;
    }

    // Rank results
    let ranked = ranking::rank(&tokens, &candidates, &pages, &index);

    println!("Results (top {}):\n", args.top);
    for (i, result) in ranked.iter().take(args.top).enumerate() {
        let page = &pages[result.doc_id];
        let title = page["title"].as_str().unwrap_or("No title");
        let url = page["url"].as_str().unwrap_or("No URL");
        println!("{}. [score: {:.4}] {}", i + 1, result.score, title);
        println!("   {}\n", url);
    }
}
