mod fetcher;
mod parser;
mod storage;

use clap::Parser;
use std::collections::HashSet;
use storage::Page;

#[derive(Parser)]
#[command(name = "crawler")]
#[command(about = "Mini web crawler for search-engine")]
struct Args {
    #[arg(long)]
    url: String,

    #[arg(long, default_value_t = 1)]
    depth: u32,

    #[arg(long, default_value_t = 20)]
    max_pages: usize,

    #[arg(long, default_value = "../../data/pages.json")]
    output: String,
}

fn main() {
    let args = Args::parse();

    println!("Starting crawler...");
    println!("Seed URL: {}", args.url);
    println!("Max depth: {}", args.depth);
    println!("Max pages: {}", args.max_pages);

    let mut visited: HashSet<String> = HashSet::new();
    let mut pages: Vec<Page> = Vec::new();

    crawl(
        &args.url,
        0,
        args.depth,
        args.max_pages,
        &mut visited,
        &mut pages,
    );

    storage::save(&pages, &args.output);
}

fn crawl(
    url: &str,
    current_depth: u32,
    max_depth: u32,
    max_pages: usize,
    visited: &mut HashSet<String>,
    pages: &mut Vec<Page>,
) {
    if pages.len() >= max_pages || current_depth > max_depth || visited.contains(url) {
        return;
    }

    visited.insert(url.to_string());
    println!("[depth {}] Crawling: {}", current_depth, url);

    let html = match fetcher::fetch(url) {
        Some(h) => h,
        None => {
            println!("  Error downloading: {}", url);
            return;
        }
    };

    let parsed = parser::parse(&html, url);

    pages.push(Page {
        url: url.to_string(),
        title: parsed.title,
        content: parsed.content,
        depth: current_depth,
    });

    if current_depth < max_depth {
        for link in &parsed.links {
            if pages.len() >= max_pages {
                break;
            }
            crawl(
                link,
                current_depth + 1,
                max_depth,
                max_pages,
                visited,
                pages,
            );
        }
    }
}
