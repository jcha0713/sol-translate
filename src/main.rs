pub mod chunker;
pub mod cli;
pub mod markdown;
pub mod progress;
pub mod prompt;
pub mod sol;
pub mod translator;

use anyhow::{bail, Context, Result};
use clap::Parser;
use cli::{Cli, Commands};
use std::fs;
use std::io::{self, Write};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Fetch {
            url,
            to,
            from,
            output,
            ollama_url,
            model,
            chunk_size,
            skip_code,
            skip_html,
            sol_path,
        } => {
            run_fetch(
                url,
                to,
                from,
                output,
                ollama_url,
                model,
                chunk_size,
                skip_code,
                skip_html,
                sol_path,
            )
            .await?;
        }
    }

    Ok(())
}

async fn run_fetch(
    url: String,
    target_lang: String,
    source_lang: Option<String>,
    output: Option<String>,
    ollama_url: String,
    model: String,
    chunk_size: usize,
    skip_code: bool,
    skip_html: bool,
    sol_path: Option<String>,
) -> Result<()> {
    // Step 1: Fetch markdown from sol
    eprintln!("Fetching {} with sol...", url);
    let sol = sol::SolClient::new(sol_path);
    let markdown = sol.fetch(&url).context("Failed to fetch URL with sol")?;
    eprintln!("Fetched {} characters of markdown", markdown.len());

    // Step 2: Parse markdown and extract translatable text
    eprintln!("Parsing markdown...");
    let parser = markdown::MarkdownParser::new(skip_code, skip_html);
    let text_nodes = parser
        .extract_text_nodes(&markdown)
        .context("Failed to parse markdown")?;

    if text_nodes.is_empty() {
        bail!("No translatable text found in the document");
    }

    eprintln!("Found {} text nodes to translate", text_nodes.len());

    // Step 3: Create chunks
    let chunker = chunker::Chunker::new(chunk_size);
    let chunks = chunker
        .create_chunks(text_nodes)
        .context("Failed to create translation chunks")?;
    eprintln!("Created {} translation chunks", chunks.len());

    // Step 4: Translate chunks
    let source = source_lang.unwrap_or_else(|| "auto".to_string());
    eprintln!(
        "Translating from {} to {} using {}...",
        source, target_lang, model
    );

    let translator = translator::Translator::new(
        &ollama_url,
        &model,
        &source,
        &target_lang,
    )
    .context("Failed to initialize translator")?;

    let translations = translator
        .translate_chunks(chunks)
        .await
        .context("Translation failed")?;

    // Step 5: Reconstruct markdown with translations
    eprintln!("Reconstructing markdown...");
    let translated_markdown = parser
        .reconstruct_with_translations(&markdown, translations)
        .context("Failed to reconstruct markdown")?;

    // Step 6: Output result
    if let Some(output_path) = output {
        fs::write(&output_path, translated_markdown)
            .with_context(|| format!("Failed to write output to {}", output_path))?;
        eprintln!("Translation saved to {}", output_path);
    } else {
        io::stdout().write_all(translated_markdown.as_bytes())?;
    }

    Ok(())
}
