use reqwest::blocking::Client;

pub fn fetch(url: &str) -> Option<String> {
    let client = Client::builder()
        .user_agent("search-engine-crawler/0.1")
        .build()
        .ok()?;

    let response = client.get(url).send().ok()?;

    if response.status().is_success() {
        response.text().ok()
    } else {
        None
    }
}
