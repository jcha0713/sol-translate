use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "sol-translate")]
#[command(about = "Translate web pages from sol output using Ollama/TranslateGemma")]
#[command(version = "0.1.0")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Fetch a URL with sol and translate it
    Fetch {
        /// URL to fetch
        url: String,

        /// Target language code (e.g., ko, en, ja)
        #[arg(short, long)]
        to: String,

        /// Source language code (optional, auto-detect if not specified)
        #[arg(short, long)]
        from: Option<String>,

        /// Output file (default: stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Ollama endpoint
        #[arg(long, default_value = "http://localhost:11434")]
        ollama_url: String,

        /// Model name
        #[arg(short, long, default_value = "translategemma:4b")]
        model: String,

        /// Max characters per translation request
        #[arg(long, default_value_t = 8000)]
        chunk_size: usize,

        /// Skip code blocks
        #[arg(long)]
        skip_code: bool,

        /// Skip raw HTML blocks
        #[arg(long)]
        skip_html: bool,

        /// Path to sol binary (default: "sol" in PATH)
        #[arg(long)]
        sol_path: Option<String>,
    },
}
