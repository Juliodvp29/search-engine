use crate::searcher::InvertedIndex;

pub struct ScoredResult {
    pub doc_id: usize,
    pub score: f64,
}

// Parameters BM25
const K1: f64 = 1.2;
const B: f64 = 0.75;

pub fn rank(
    query_tokens: &[String],
    candidate_ids: &[usize],
    pages: &[serde_json::Value],
    index: &InvertedIndex,
) -> Vec<ScoredResult> {
    let total_docs = pages.len() as f64;

    // Calculate average document length
    let avg_doc_len = pages
        .iter()
        .map(|p| {
            let content = p["content"].as_str().unwrap_or("");
            let title = p["title"].as_str().unwrap_or("");
            (content.split_whitespace().count() + title.split_whitespace().count()) as f64
        })
        .sum::<f64>()
        / total_docs;

    let mut results: Vec<ScoredResult> = Vec::new();

    for &doc_id in candidate_ids {
        let page = &pages[doc_id];
        let content = page["content"].as_str().unwrap_or("");
        let title = page["title"].as_str().unwrap_or("");

        let mut full_text = title.to_string();
        full_text.push(' ');
        full_text.push_str(content);

        let words: Vec<&str> = full_text.split_whitespace().collect();
        let doc_len = words.len() as f64;

        let mut score = 0.0;

        for token in query_tokens {
            // TF: frequency of the token in the document
            let tf = words
                .iter()
                .filter(|&&w| w.to_lowercase() == *token)
                .count() as f64;

            if tf == 0.0 {
                continue;
            }

            // IDF with smoothing
            let docs_with_token = index.get(token).map(|d| d.len()).unwrap_or(1) as f64;

            let idf = ((total_docs - docs_with_token + 0.5) / (docs_with_token + 0.5) + 1.0).ln();

            // BM25
            let bm25 = idf * (tf * (K1 + 1.0)) / (tf + K1 * (1.0 - B + B * doc_len / avg_doc_len));

            score += bm25;
        }

        results.push(ScoredResult { doc_id, score });
    }

    // Sort by score descending
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    results
}
