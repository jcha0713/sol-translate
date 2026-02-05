/// Generate TranslateGemma prompt with proper format
/// Format from: https://ollama.com/library/translategemma
pub fn create_translation_prompt(text: &str, source_lang: &str, target_lang: &str) -> String {
    format!(
        r#"You are a professional {} ({}) to {} ({}) translator. Your goal is to accurately convey the meaning and nuances of the original {} text while adhering to {} grammar, vocabulary, and cultural sensitivities.
Produce only the {} translation, without any additional explanations or commentary. Please translate the following {} text into {}:


{}"#,
        language_name(source_lang),
        source_lang,
        language_name(target_lang),
        target_lang,
        language_name(source_lang),
        language_name(target_lang),
        language_name(target_lang),
        language_name(source_lang),
        language_name(target_lang),
        text
    )
}

fn language_name(code: &str) -> &str {
    match code {
        "ko" => "Korean",
        "en" => "English",
        "ja" => "Japanese",
        "zh" => "Chinese",
        "es" => "Spanish",
        "fr" => "French",
        "de" => "German",
        "it" => "Italian",
        "pt" => "Portuguese",
        "ru" => "Russian",
        _ => code, // Fallback to code itself
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_format() {
        let prompt = create_translation_prompt("Hello", "en", "ko");

        assert!(prompt.contains("English (en) to Korean (ko)"));
        assert!(prompt.contains("Hello"));
        assert!(prompt.contains("without any additional explanations"));
        assert!(prompt.contains("\n\n\nHello")); // Two blank lines before text
    }
}
