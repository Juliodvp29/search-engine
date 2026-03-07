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

    // Load existing pages if the file already exists
    let mut existing_pages: Vec<Page> = if Path::new(output_path).exists() {
        let raw = fs::read_to_string(output_path).unwrap_or_default();
        serde_json::from_str(&raw).unwrap_or_default()
    } else {
        Vec::new()
    };

    // Avoid duplicates by URL
    let existing_urls: std::collections::HashSet<String> =
        existing_pages.iter().map(|p| p.url.clone()).collect();

    let new_pages: Vec<Page> = pages
        .iter()
        .filter(|p| !existing_urls.contains(&p.url))
        .cloned()
        .collect();

    println!(
        "New pages: {} | Existing pages: {}",
        new_pages.len(),
        existing_pages.len()
    );

    existing_pages.extend(new_pages);

    let json = serde_json::to_string_pretty(&existing_pages).expect("Error serializing pages");

    fs::write(output_path, json).expect("Error saving pages.json");

    println!(
        "Total saved: {} pages in {}",
        existing_pages.len(),
        output_path
    );
}
