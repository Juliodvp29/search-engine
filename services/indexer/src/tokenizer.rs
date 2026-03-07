pub fn tokenize(text: &str) -> Vec<String> {
    let stopwords = vec![
        "a", "an", "the", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
        "from", "is", "it", "its", "was", "are", "were", "be", "been", "being", "have", "has",
        "had", "do", "does", "did", "will", "would", "could", "should", "may", "might", "shall",
        "can", "this", "that", "these", "those", "as", "if", "not", "no", "so", "up", "out",
        "about", "into", "than", "then", "when", "which", "who", "what", "how", "all", "also",
    ];

    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .filter(|word| word.len() > 2)
        .filter(|word| !stopwords.contains(word))
        .map(|word| word.to_string())
        .collect()
}
