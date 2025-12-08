// Location: arpadata/tests/integration_test.rs

use arpadata::config::Config;
use arpadata::core::types::{CodeGenConfig, Language, CodeType, Complexity};

#[test]
fn test_config_loading() {
    let config = Config::from_env();
    assert!(config.is_ok());
}

#[test]
fn test_code_gen_config_validation() {
    let config = CodeGenConfig {
        language: Language::Python,
        code_type: CodeType::Function,
        min_lines: 50,
        max_lines: 150,
        variations: 3,
        complexity: Complexity::Intermediate,
        topic: "test".to_string(),
        quality_threshold: 0.7,
    };

    assert_eq!(config.min_lines, 50);
    assert_eq!(config.max_lines, 150);
    assert!(config.variations > 0);
}

#[test]
fn test_language_extensions() {
    assert_eq!(Language::Python.extension(), "py");
    assert_eq!(Language::JavaScript.extension(), "js");
    assert_eq!(Language::Rust.extension(), "rs");
    assert_eq!(Language::Java.extension(), "java");
}

#[test]
fn test_complexity_pricing() {
    assert_eq!(Complexity::Beginner.price_per_1k(), 2.0);
    assert_eq!(Complexity::Intermediate.price_per_1k(), 5.0);
    assert_eq!(Complexity::Advanced.price_per_1k(), 10.0);
    assert_eq!(Complexity::Expert.price_per_1k(), 20.0);
}
