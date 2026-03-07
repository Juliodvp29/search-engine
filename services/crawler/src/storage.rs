use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone)]
pub struct Page {
    pub url: String,
    pub title: String,
    pub content: String,
    pub depth: u32,
}

pub fn save(pages: &[Page], output_path: &str) {
    let dir = Path::new(output_path).parent().unwrap();
    if !dir.exists() {
        fs::create_dir_all(dir).expect("Could not create data/ directory");
    }

    let json = serde_json::to_string_pretty(pages).expect("Error serializing pages");

    fs::write(output_path, json).expect("Error saving pages.json");

    println!("Saved {} pages to {}", pages.len(), output_path);
}
