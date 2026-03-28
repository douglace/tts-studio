pub fn split_text(text: &str, max_chars: usize) -> Vec<String> {
    let paragraphs: Vec<&str> = text.split("\n\n").collect();
    let mut chunks = Vec::new();

    for para in paragraphs {
        let trimmed = para.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.len() <= max_chars {
            chunks.push(trimmed.to_string());
        } else {
            chunks.extend(split_by_sentence(trimmed, max_chars));
        }
    }

    if chunks.is_empty() {
        vec![text.to_string()]
    } else {
        chunks
    }
}

fn split_by_sentence(text: &str, max_chars: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for sentence in text.split_inclusive(|c| c == '.' || c == '!' || c == '?') {
        if current.len() + sentence.len() > max_chars && !current.is_empty() {
            chunks.push(current.trim().to_string());
            current = String::new();
        }
        current.push_str(sentence);
    }

    if !current.trim().is_empty() {
        chunks.push(current.trim().to_string());
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_text_no_split() {
        let result = split_text("Hello world", 1000);
        assert_eq!(result, vec!["Hello world"]);
    }

    #[test]
    fn test_split_by_paragraph() {
        let text = "First paragraph.\n\nSecond paragraph.\n\nThird paragraph.";
        let result = split_text(text, 30);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], "First paragraph.");
        assert_eq!(result[1], "Second paragraph.");
        assert_eq!(result[2], "Third paragraph.");
    }

    #[test]
    fn test_split_long_paragraph_by_sentence() {
        let text = "First sentence. Second sentence. Third sentence. Fourth sentence.";
        let result = split_text(text, 40);
        assert!(result.len() >= 2);
        for chunk in &result {
            assert!(!chunk.is_empty());
        }
    }

    #[test]
    fn test_empty_paragraphs_skipped() {
        let text = "Hello.\n\n\n\nWorld.";
        let result = split_text(text, 1000);
        assert_eq!(result.len(), 2);
    }
}
