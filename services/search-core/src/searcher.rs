use std::collections::HashMap;

pub type InvertedIndex = HashMap<String, Vec<usize>>;

pub fn search(tokens: &[String], index: &InvertedIndex) -> Vec<usize> {
    let mut doc_ids: Vec<usize> = Vec::new();

    for token in tokens {
        if let Some(docs) = index.get(token) {
            for &doc_id in docs {
                if !doc_ids.contains(&doc_id) {
                    doc_ids.push(doc_id);
                }
            }
        }
    }

    doc_ids
}
