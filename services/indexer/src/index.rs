use crate::tokenizer::tokenize;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct Page {
    pub url: String,
    pub title: String,
    pub content: String,
}

pub type InvertedIndex = HashMap<String, Vec<usize>>;

pub fn build(pages: &[Page]) -> InvertedIndex {
    let mut index: InvertedIndex = HashMap::new();

    for (doc_id, page) in pages.iter().enumerate() {
        let mut text = page.title.clone();
        text.push(' ');
        text.push_str(&page.content);

        let tokens = tokenize(&text);

        for token in tokens {
            index.entry(token).or_default().push(doc_id);
        }
    }

    // Delete duplicates in each list
    for doc_list in index.values_mut() {
        doc_list.sort();
        doc_list.dedup();
    }

    index
}
