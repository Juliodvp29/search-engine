mod index;
mod tokenizer;

use std::fs;

fn main() {
    let input_path = "../../data/pages.json";
    let output_path = "../../data/index.json";

    println!("Reading pages from {}...", input_path);

    let raw = fs::read_to_string(input_path).expect("Could not read pages.json");

    let pages: Vec<index::Page> = serde_json::from_str(&raw).expect("Error parsing pages.json");

    println!("Loaded pages: {}", pages.len());

    let inverted_index = index::build(&pages);

    println!("Indexed tokens: {}", inverted_index.len());

    let json = serde_json::to_string_pretty(&inverted_index).expect("Error serializing index");

    fs::write(output_path, json).expect("Error saving index.json");

    println!("Index saved to {}", output_path);
}
