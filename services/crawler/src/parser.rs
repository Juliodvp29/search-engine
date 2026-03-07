use scraper::{Html, Selector};

pub struct ParsedPage {
    pub title: String,
    pub content: String,
    pub links: Vec<String>,
}

pub fn parse(html: &str, base_url: &str) -> ParsedPage {
    let document = Html::parse_document(html);

    // Extract title
    let title_selector = Selector::parse("title").unwrap();
    let title = document
        .select(&title_selector)
        .next()
        .map(|e| e.text().collect::<String>().trim().to_string())
        .unwrap_or_default();

    // Extract only text paragraphs, ignoring script/style
    let p_selector = Selector::parse("p").unwrap();
    let content = document
        .select(&p_selector)
        .map(|e| e.text().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    // Extract links
    let link_selector = Selector::parse("a[href]").unwrap();
    let links = document
        .select(&link_selector)
        .filter_map(|e| e.value().attr("href"))
        .filter_map(|href| resolve_url(href, base_url))
        .collect();

    ParsedPage {
        title,
        content,
        links,
    }
}

fn resolve_url(href: &str, base_url: &str) -> Option<String> {
    let base_domain = extract_domain(base_url)?;

    let full_url = if href.starts_with("http://") || href.starts_with("https://") {
        href.to_string()
    } else if href.starts_with('/') {
    // Avoid hrefs that already contain the domain like //domain.com/...
    if href.starts_with("//") {
        return None;
    }
    let base = base_url.trim_end_matches('/');
    let domain = base.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
    format!("{}{}", domain, href)
} else {
        return None;
    };

    // Only accept links from the same domain
    let link_domain = extract_domain(&full_url)?;
    if link_domain != base_domain {
        return None;
    }

    Some(full_url)
}

fn extract_domain(url: &str) -> Option<String> {
    let without_scheme = url.split("://").nth(1)?;
    let domain = without_scheme.split('/').next()?;
    Some(domain.to_string())
}
