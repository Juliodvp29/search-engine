mod fetcher;
mod parser;
mod storage;

use clap::Parser;
use futures::future::join_all;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use storage::Page;
use tokio::sync::Semaphore;

#[derive(Parser)]
#[command(name = "crawler")]
#[command(about = "Mini concurrent web crawler for search-engine")]
struct Args {
    #[arg(long)]
    url: String,

    #[arg(long, default_value_t = 1)]
    depth: u32,

    #[arg(long, default_value_t = 20)]
    max_pages: usize,

    #[arg(long, default_value_t = 5)]
    concurrent: usize,

    #[arg(long, default_value = "../../data/pages.json")]
    output: String,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    println!("Starting concurrent crawler...");
    println!("Seed URL: {}", args.url);
    println!("Max depth: {}", args.depth);
    println!("Max pages: {}", args.max_pages);
    println!("Concurrency: {}", args.concurrent);

    let visited: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(HashSet::new()));
    let pages: Arc<Mutex<Vec<Page>>> = Arc::new(Mutex::new(Vec::new()));
    let semaphore = Arc::new(Semaphore::new(args.concurrent));

    crawl_level(
        vec![args.url],
        0,
        args.depth,
        args.max_pages,
        visited,
        pages.clone(),
        semaphore,
    )
    .await;

    let pages = pages.lock().unwrap();
    storage::save(&pages, &args.output);
}

async fn crawl_level(
    urls: Vec<String>,
    current_depth: u32,
    max_depth: u32,
    max_pages: usize,
    visited: Arc<Mutex<HashSet<String>>>,
    pages: Arc<Mutex<Vec<Page>>>,
    semaphore: Arc<Semaphore>,
) {
    if current_depth > max_depth {
        return;
    }

    // Filter already visited URLs and respect max_pages
    let urls_to_fetch: Vec<String> = {
        let visited_lock = visited.lock().unwrap();
        let pages_lock = pages.lock().unwrap();
        urls.into_iter()
            .filter(|u| !visited_lock.contains(u))
            .take(max_pages.saturating_sub(pages_lock.len()))
            .collect()
    };

    if urls_to_fetch.is_empty() {
        return;
    }

    // Mark as visited
    {
        let mut visited_lock = visited.lock().unwrap();
        for url in &urls_to_fetch {
            visited_lock.insert(url.clone());
        }
    }

    // Launch all requests in parallel
    let tasks: Vec<_> = urls_to_fetch
        .into_iter()
        .map(|url| {
            let sem = semaphore.clone();
            let pages = pages.clone();
            let visited = visited.clone();

            tokio::spawn(async move {
                let _permit = sem.acquire().await.unwrap();

                println!("[depth {}] Crawling: {}", current_depth, url);

                let html = tokio::task::spawn_blocking({
                    let url = url.clone();
                    move || fetcher::fetch(&url)
                })
                .await
                .unwrap_or(None);

                let html = match html {
                    Some(h) => h,
                    None => {
                        println!("  Error downloading: {}", url);
                        return vec![];
                    }
                };

                let parsed = parser::parse(&html, &url);

                {
                    let mut pages_lock = pages.lock().unwrap();
                    pages_lock.push(Page {
                        url: url.clone(),
                        title: parsed.title,
                        content: parsed.content,
                        depth: current_depth,
                    });
                    println!("  Saved ({} pages total)", pages_lock.len());
                }

                // Return links for the next level
                if current_depth < max_depth {
                    let visited_lock = visited.lock().unwrap();
                    parsed
                        .links
                        .into_iter()
                        .filter(|l| !visited_lock.contains(l))
                        .collect()
                } else {
                    vec![]
                }
            })
        })
        .collect();

    // Wait for all tasks and collect links
    let results = join_all(tasks).await;
    let next_urls: Vec<String> = results
        .into_iter()
        .filter_map(|r| r.ok())
        .flatten()
        .collect();

    // Recursive call to the next level
    if !next_urls.is_empty() {
        Box::pin(crawl_level(
            next_urls,
            current_depth + 1,
            max_depth,
            max_pages,
            visited,
            pages,
            semaphore,
        ))
        .await;
    }
}
