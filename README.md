# sol-translate

Translate web pages from sol output using Ollama/TranslateGemma.

## Installation

### Prerequisites

- Rust 1.75 or later
- [sol](https://github.com/thetinygoat/sol) installed and set up
- [Ollama](https://ollama.com) running with translategemma model pulled

### Build from source

```bash
git clone <repository>
cd sol-translate
cargo build --release
```

The binary will be at `target/release/sol-translate`.

## Usage

### Basic usage

```bash
# Translate a web page to Korean
sol-translate fetch https://example.com --to ko --output output.md

# Translate to English, output to stdout
sol-translate fetch https://example.jp --to en
```

### Options

```
sol-translate fetch <URL> --to <LANG> [OPTIONS]

Options:
  --to <LANG>           Target language code (required)
  --from <LANG>         Source language (optional, auto-detect)
  --output <FILE>       Output file (default: stdout)
  --ollama-url <URL>    Ollama endpoint [default: http://localhost:11434]
  --model <MODEL>       Model name [default: translategemma:4b]
  --chunk-size <SIZE>   Max chars per request [default: 8000]
  --skip-code           Skip code blocks
  --skip-html           Skip raw HTML blocks
```

### Examples

```bash
# Translate a blog post to Korean
sol-translate fetch \
  https://www.pauladamsmith.com/blog/2025/09/classic-mac-patterns.html \
  --to ko \
  --output classic_mac_patterns_ko.md

# Use larger model for better quality
sol-translate fetch https://example.com --to ko --model translategemma:12b

# Skip code blocks
sol-translate fetch https://docs.example.com --to ko --skip-code
```

## How it works

1. **Fetch**: Calls `sol fetch` to get clean markdown from the URL
2. **Parse**: Extracts translatable text nodes (paragraphs, link text, alt text, table cells)
3. **Chunk**: Groups text into chunks that fit within token limits
4. **Translate**: Sends chunks to Ollama/TranslateGemma for translation
5. **Reconstruct**: Builds translated markdown preserving original structure

## Supported Languages

Any language supported by TranslateGemma:
- Korean (ko)
- English (en)
- Japanese (ja)
- Chinese (zh)
- Spanish (es)
- French (fr)
- German (de)
- Italian (it)
- Portuguese (pt)
- Russian (ru)
- And many more...

## License

MIT
