use crate::markdown::TextNode;
use anyhow::{bail, Result};

/// A chunk of text to be translated
#[derive(Debug)]
pub struct Chunk {
    pub texts: Vec<String>,
    pub total_chars: usize,
}

pub struct Chunker {
    max_size: usize,
}

impl Chunker {
    pub fn new(max_size: usize) -> Self {
        Self { max_size }
    }

    /// Group text nodes into chunks that don't exceed max_size
    pub fn create_chunks(&self, nodes: Vec<TextNode>) -> Result<Vec<Chunk>> {
        let mut chunks = Vec::new();
        let mut current_chunk = Chunk {
            texts: Vec::new(),
            total_chars: 0,
        };

        for node in nodes {
            let text_len = node.text.len();

            // If single text is larger than max_size, fail fast
            if text_len > self.max_size {
                bail!(
                    "Single text section is too large ({} chars). Max chunk size is {} chars. \
                     Consider increasing --chunk-size or splitting the content manually.",
                    text_len,
                    self.max_size
                );
            }

            // If adding this text would exceed max_size, start new chunk
            if current_chunk.total_chars + text_len > self.max_size
                && !current_chunk.texts.is_empty()
            {
                chunks.push(current_chunk);
                current_chunk = Chunk {
                    texts: Vec::new(),
                    total_chars: 0,
                };
            }

            current_chunk.texts.push(node.text);
            current_chunk.total_chars += text_len;
        }

        // Don't forget the last chunk
        if !current_chunk.texts.is_empty() {
            chunks.push(current_chunk);
        }

        Ok(chunks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunking() {
        let chunker = Chunker::new(25);

        let nodes = vec![
            TextNode {
                text: "Short text".to_string(),
            },
            TextNode {
                text: "Another short".to_string(),
            },
            TextNode {
                text: "This is longer text".to_string(),
            },
        ];

        let chunks = chunker.create_chunks(nodes).unwrap();

        // With max_size=25:
        // - "Short text" (10) fits
        // - "Another short" (13) would make 23, still fits
        // - "This is longer text" (19) would make 42 > 25, so new chunk
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].texts.len(), 2); // First two fit together
        assert_eq!(chunks[1].texts.len(), 1); // Third one is separate
    }

    #[test]
    fn test_oversized_text_fails() {
        let chunker = Chunker::new(10);

        let nodes = vec![TextNode {
            text: "This is way too long for the chunk size".to_string(),
        }];

        let result = chunker.create_chunks(nodes);
        assert!(result.is_err());
    }
}
