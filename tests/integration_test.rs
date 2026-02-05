use sol_translate::chunker::Chunker;
use sol_translate::markdown::{MarkdownParser, TextNode};
use sol_translate::prompt::create_translation_prompt;

#[test]
fn test_markdown_parsing() {
    let parser = MarkdownParser::new(false, false);
    let markdown = "# Hello World\n\nThis is a test.\n\n[Link text](https://example.com)";

    let nodes = parser.extract_text_nodes(markdown).unwrap();

    assert!(!nodes.is_empty());
    // Should extract "Hello World", "This is a test.", and "Link text"
    let texts: Vec<String> = nodes.iter().map(|n| n.text.clone()).collect();
    assert!(texts.iter().any(|t| t.contains("Hello World")));
    assert!(texts.iter().any(|t| t.contains("This is a test")));
}

#[test]
fn test_chunking() {
    let chunker = Chunker::new(100); // Large enough for all test texts

    let nodes = vec![
        TextNode {
            text: "Short text".to_string(),
        },
        TextNode {
            text: "Another short text".to_string(),
        },
        TextNode {
            text: "Third text".to_string(),
        },
    ];

    let chunks = chunker.create_chunks(nodes).unwrap();

    // All should fit in one chunk with size 100
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].texts.len(), 3);
}

#[test]
fn test_prompt_format() {
    let prompt = create_translation_prompt("Hello", "en", "ko");

    assert!(prompt.contains("English (en) to Korean (ko)"));
    assert!(prompt.contains("Hello"));
    assert!(prompt.contains("without any additional explanations"));
    assert!(prompt.contains("\n\n\nHello")); // Two blank lines before text
}

#[test]
fn test_markdown_reconstruction() {
    let parser = MarkdownParser::new(false, false);
    let markdown = "# Hello\n\nWorld";

    let nodes = parser.extract_text_nodes(markdown).unwrap();

    // Create translations matching the number of text nodes
    let translations: Vec<String> = nodes.iter().map(|n| n.text.clone()).collect();

    let reconstructed = parser
        .reconstruct_with_translations(markdown, translations)
        .unwrap();

    // Should preserve structure
    assert!(reconstructed.contains("# Hello"));
    assert!(reconstructed.contains("World"));
}
