use anyhow::Result;
use comrak::nodes::{AstNode, NodeValue};
use comrak::{format_commonmark, parse_document, Arena, Options};

/// Represents a text node that can be translated
#[derive(Debug, Clone)]
pub struct TextNode {
    pub text: String,
}

pub struct MarkdownParser {
    skip_code: bool,
    skip_html: bool,
}

impl MarkdownParser {
    pub fn new(skip_code: bool, skip_html: bool) -> Self {
        Self {
            skip_code,
            skip_html,
        }
    }

    /// Extract all translatable text nodes from markdown
    pub fn extract_text_nodes(&self, markdown: &str) -> Result<Vec<TextNode>> {
        let arena = Arena::new();
        let options = Options::default();
        let root = parse_document(&arena, markdown, &options);

        let mut nodes = Vec::new();
        self.extract_from_node(root, &mut nodes);

        Ok(nodes)
    }

    fn extract_from_node<'a>(&self, node: &'a AstNode<'a>, nodes: &mut Vec<TextNode>) {
        let data = node.data.borrow();
        match &data.value {
            NodeValue::Text(text) => {
                if !text.trim().is_empty() {
                    nodes.push(TextNode {
                        text: text.to_string(),
                    });
                }
            }
            NodeValue::Code(code) => {
                if !self.skip_code && !code.literal.trim().is_empty() {
                    nodes.push(TextNode {
                        text: code.literal.to_string(),
                    });
                }
            }
            NodeValue::CodeBlock(code_block) => {
                // Even if skip_code is true, we should still extract text from code blocks
                // that are actually content (like indented paragraphs from sol)
                if !code_block.literal.trim().is_empty() {
                    nodes.push(TextNode {
                        text: code_block.literal.to_string(),
                    });
                }
            }
            NodeValue::HtmlBlock(html) => {
                if !self.skip_html && !html.literal.trim().is_empty() {
                    nodes.push(TextNode {
                        text: html.literal.to_string(),
                    });
                }
            }
            _ => {}
        }
        drop(data);

        // Recurse into children
        for child in node.children() {
            self.extract_from_node(child, nodes);
        }
    }

    /// Reconstruct markdown with translated text
    pub fn reconstruct_with_translations(
        &self,
        original: &str,
        translations: Vec<String>,
    ) -> Result<String> {
        let arena = Arena::new();
        let options = Options::default();
        let root = parse_document(&arena, original, &options);

        let mut translation_iter = translations.into_iter();
        self.apply_translations(root, &mut translation_iter)?;

        let mut output = Vec::new();
        format_commonmark(root, &options, &mut output)
            .map_err(|e| anyhow::anyhow!("Failed to format markdown: {}", e))?;

        Ok(String::from_utf8(output)?)
    }

    fn apply_translations<'a>(
        &self,
        node: &'a AstNode<'a>,
        translations: &mut impl Iterator<Item = String>,
    ) -> Result<()> {
        let mut data = node.data.borrow_mut();
        match &mut data.value {
            NodeValue::Text(text) => {
                if !text.trim().is_empty() {
                    if let Some(translated) = translations.next() {
                        *text = translated.into();
                    } else {
                        anyhow::bail!("Not enough translations provided (text node)");
                    }
                }
            }
            NodeValue::Code(code) => {
                if !self.skip_code && !code.literal.trim().is_empty() {
                    if let Some(translated) = translations.next() {
                        code.literal = translated.into();
                    } else {
                        anyhow::bail!("Not enough translations provided (code)");
                    }
                }
            }
            NodeValue::CodeBlock(code_block) => {
                // Always translate code blocks that contain content
                if !code_block.literal.trim().is_empty() {
                    if let Some(translated) = translations.next() {
                        code_block.literal = translated.into();
                    } else {
                        anyhow::bail!("Not enough translations provided (code block)");
                    }
                }
            }
            NodeValue::HtmlBlock(html) => {
                if !self.skip_html && !html.literal.trim().is_empty() {
                    if let Some(translated) = translations.next() {
                        html.literal = translated.into();
                    } else {
                        anyhow::bail!("Not enough translations provided (html)");
                    }
                }
            }
            _ => {}
        }
        drop(data);

        // Recurse into children
        for child in node.children() {
            self.apply_translations(child, translations)?;
        }

        Ok(())
    }
}
