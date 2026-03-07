use crate::searcher::InvertedIndex;

pub struct ScoredResult {
    pub doc_id: usize,
    pub score: f64,
}

pub fn rank(
    query_tokens: &[String],
    candidate_ids: &[usize],
    pages: &[serde_json::Value],
    index: &InvertedIndex,
) -> Vec<ScoredResult> {
    let total_docs = pages.len() as f64;
    let mut results: Vec<ScoredResult> = Vec::new();

    for &doc_id in candidate_ids {
        let page = &pages[doc_id];
        let content = page["content"].as_str().unwrap_or("");
        let title = page["title"].as_str().unwrap_or("");

        let mut full_text = title.to_string();
        full_text.push(' ');
        full_text.push_str(content);

        let words: Vec<&str> = full_text.split_whitespace().collect();
        let total_words = words.len() as f64;

        let mut score = 0.0;

        for token in query_tokens {
            // TF: frequency of the token in the document
            let tf = if total_words > 0.0 {
                words
                    .iter()
                    .filter(|&&w| w.to_lowercase() == *token)
                    .count() as f64
                    / total_words
            } else {
                0.0
            };

            // IDF: inverse of the frequency in documents
            let docs_with_token = index.get(token).map(|d| d.len()).unwrap_or(1) as f64;
            let idf = (total_docs / docs_with_token).ln();

            score += tf * idf;
        }

        results.push(ScoredResult { doc_id, score });
    }

    // Sort by score descending
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    results
}
