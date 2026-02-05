use crate::chunker::Chunk;
use crate::prompt::create_translation_prompt;
use crate::progress::ProgressIndicator;
use anyhow::Result;
use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::generation::parameters::{KeepAlive, TimeUnit};
use ollama_rs::models::ModelOptions;
use ollama_rs::Ollama;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::sleep;

pub struct Translator {
    ollama: Ollama,
    model: String,
    source_lang: String,
    target_lang: String,
    max_retries: u32,
    concurrency_limit: usize,
}

impl Translator {
    pub fn new(
        ollama_url: &str,
        model: &str,
        source_lang: &str,
        target_lang: &str,
    ) -> Result<Self> {
        let url = ollama_url.trim();
        
        // Use default Ollama if URL is default
        let ollama = if url == "http://localhost:11434" || url == "localhost:11434" || url == "localhost" {
            Ollama::default()
        } else {
            // Parse custom URL
            let (host, port) = if url.starts_with("http://") || url.starts_with("https://") {
                let url_without_scheme = url
                    .trim_start_matches("http://")
                    .trim_start_matches("https://");
                
                let parts: Vec<&str> = url_without_scheme.split(':').collect();
                let host = parts.first().unwrap_or(&"localhost").to_string();
                let port = parts
                    .get(1)
                    .and_then(|p| p.split('/').next())
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(11434);
                (host, port)
            } else if url.contains(':') {
                let parts: Vec<&str> = url.split(':').collect();
                let host = parts.first().unwrap_or(&"localhost").to_string();
                let port = parts
                    .get(1)
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(11434);
                (host, port)
            } else {
                (url.to_string(), 11434)
            };

            Ollama::new(host, port)
        };

        Ok(Self {
            ollama,
            model: model.to_string(),
            source_lang: source_lang.to_string(),
            target_lang: target_lang.to_string(),
            max_retries: 3,
            concurrency_limit: 4, // Process 4 texts concurrently
        })
    }

    pub async fn translate_chunks(
        &self,
        chunks: Vec<Chunk>,
    ) -> Result<Vec<String>> {
        // Flatten all texts from all chunks with their global index
        let mut all_texts: Vec<(usize, String)> = Vec::new();
        let mut global_idx = 0;
        for chunk in chunks {
            for text in chunk.texts {
                all_texts.push((global_idx, text));
                global_idx += 1;
            }
        }

        let progress = Arc::new(ProgressIndicator::new(all_texts.len() as u64));
        let total_texts = all_texts.len();
        
        // Create semaphore to limit concurrency
        let semaphore = Arc::new(Semaphore::new(self.concurrency_limit));
        let ollama = Arc::new(self.ollama.clone());
        
        // Create translation tasks for each text with their index
        let mut tasks: Vec<tokio::task::JoinHandle<Result<(usize, String), anyhow::Error>>> = Vec::new();
        
        for (idx, text) in all_texts {
            let permit = semaphore.clone().acquire_owned().await?;
            let ollama = ollama.clone();
            let progress = progress.clone();
            let model = self.model.clone();
            let source_lang = self.source_lang.clone();
            let target_lang = self.target_lang.clone();
            let max_retries = self.max_retries;
            
            let task = tokio::spawn(async move {
                let _permit = permit; // Hold permit until task completes
                
                let translated = translate_single_text(
                    ollama,
                    &text,
                    idx + 1,
                    total_texts,
                    &model,
                    &source_lang,
                    &target_lang,
                    max_retries,
                ).await?;

                progress.inc(1);
                Ok((idx, translated))
            });
            
            tasks.push(task);
        }

        // Wait for all tasks to complete and collect results with their indices
        let mut indexed_results: Vec<(usize, String)> = Vec::new();
        for task in tasks {
            let (idx, translation) = task.await??;
            indexed_results.push((idx, translation));
        }
        
        // Sort by index to maintain order
        indexed_results.sort_by_key(|(idx, _)| *idx);
        
        // Extract just the translations in order
        let translations: Vec<String> = indexed_results
            .into_iter()
            .map(|(_, translation)| translation)
            .collect();

        Ok(translations)
    }
}

async fn translate_single_text(
    ollama: Arc<Ollama>,
    text: &str,
    text_num: usize,
    total_texts: usize,
    model: &str,
    source_lang: &str,
    target_lang: &str,
    max_retries: u32,
) -> Result<String> {
    let prompt = create_translation_prompt(text, source_lang, target_lang);

    let options = ModelOptions::default()
        .temperature(0.2)
        .num_predict(4000);

    let request = GenerationRequest::new(model.to_string(), prompt)
        .options(options)
        .keep_alive(KeepAlive::Until {
            time: 10,
            unit: TimeUnit::Minutes,
        });

    let mut last_error = None;

    for attempt in 0..max_retries {
        match ollama.generate(request.clone()).await {
            Ok(response) => {
                return Ok(response.response);
            }
            Err(e) => {
                last_error = Some(e);
                
                if attempt < max_retries - 1 {
                    let delay = Duration::from_secs(2u64.pow(attempt));
                    eprintln!(
                        "Text {}/{} failed (attempt {}/{}), retrying in {:?}...",
                        text_num,
                        total_texts,
                        attempt + 1,
                        max_retries,
                        delay
                    );
                    sleep(delay).await;
                }
            }
        }
    }

    anyhow::bail!(
        "Failed to translate text {}/{} after {} attempts: {:?}",
        text_num,
        total_texts,
        max_retries,
        last_error.unwrap()
    )
}
