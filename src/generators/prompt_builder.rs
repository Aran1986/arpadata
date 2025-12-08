// Location: arpadata/src/generators/prompt_builder.rs

use crate::core::types::{CodeGenConfig, Language, CodeType, Complexity};

pub struct PromptBuilder;

impl PromptBuilder {
    pub fn build_prompt(config: &CodeGenConfig, variation: u32) -> String {
        let base_prompt = Self::build_base_prompt(config);
        let variation_hint = Self::get_variation_hint(variation);
        
        format!("{}\n\n{}", base_prompt, variation_hint)
    }

    fn build_base_prompt(config: &CodeGenConfig) -> String {
        format!(
            r#"STRICT REQUIREMENTS - FOLLOW EXACTLY:

Language: {:?}
Type: {:?}
Topic: {}
Complexity: {:?}

LINE COUNT REQUIREMENT: {} to {} lines

TO MEET LINE COUNT:
- Comprehensive docstrings (3-5 lines each function)
- Detailed inline comments
- Multiple helper functions
- Error handling (try-except blocks)
- Input validation
- Type hints
- Example usage in comments

MUST INCLUDE:
1. Complete working code
2. No syntax errors
3. Proper error handling
4. Clear documentation
5. Follow best practices for {:?}

Generate COMPLETE, FUNCTIONAL code:"#,
            config.language,
            config.code_type,
            config.topic,
            config.complexity,
            config.min_lines,
            config.max_lines,
            config.language
        )
    }

    fn get_variation_hint(variation: u32) -> String {
        let hints = vec![
            "VARIATION: Use iterative approach with detailed comments.",
            "VARIATION: Optimize for performance with benchmarking.",
            "VARIATION: Focus on readability with extensive documentation.",
            "VARIATION: Add comprehensive error handling and logging.",
            "VARIATION: Use functional programming style with examples.",
        ];

        if (variation as usize) < hints.len() {
            hints[variation as usize].to_string()
        } else {
            format!("VARIATION {}: Create unique implementation.", variation + 1)
        }
    }

    pub fn clean_code_response(code: &str) -> String {
        let mut cleaned = code.to_string();
        
        // Remove markdown code blocks
        for lang in &["python", "javascript", "java", "cpp", "csharp", "go", "rust"] {
            cleaned = cleaned.replace(&format!("```{}", lang), "");
        }
        cleaned = cleaned.replace("```", "");
        
        // Trim whitespace
        cleaned.trim().to_string()
    }
}
