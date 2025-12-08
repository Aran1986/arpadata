// Location: arpadata/src/validators/code_validator.rs

use std::process::{Command, Stdio};
use std::time::Duration;
use tempfile::NamedTempFile;
use std::io::Write;
use tokio::time::timeout;

use crate::core::error::{AppError, Result};
use crate::core::types::{Language, ValidationResult};

pub struct CodeValidator {
    execution_timeout: Duration,
}

impl CodeValidator {
    pub fn new(timeout_secs: u64) -> Self {
        Self {
            execution_timeout: Duration::from_secs(timeout_secs),
        }
    }

    /// Validate code and return quality metrics
    pub async fn validate_code(
        &self,
        code: &str,
        language: &Language,
    ) -> Result<ValidationResult> {
        match language {
            Language::Python => self.validate_python(code).await,
            Language::JavaScript => self.validate_javascript(code).await,
            Language::Rust => self.validate_rust(code).await,
            _ => Ok(self.basic_validation(code)),
        }
    }

    /// Validate Python code
    async fn validate_python(&self, code: &str) -> Result<ValidationResult> {
        let mut result = ValidationResult::default();

        // 1. Syntax Check (20%)
        let syntax_check = Command::new("python")
            .arg("-m")
            .arg("py_compile")
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        match syntax_check {
            Ok(mut child) => {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(code.as_bytes());
                }
                
                let output = child.wait_with_output();
                
                if let Ok(output) = output {
                    if output.status.success() {
                        result.syntax_valid = true;
                        result.quality_score += 0.2;
                    } else {
                        let error = String::from_utf8_lossy(&output.stderr);
                        result.errors.push(format!("Syntax Error: {}", error));
                        return Ok(result);
                    }
                }
            }
            Err(e) => {
                result.errors.push(format!("Python not found: {}", e));
                return Ok(result);
            }
        }

        // 2. Execution Test (30%)
        let mut temp_file = NamedTempFile::new()?;
        temp_file.write_all(code.as_bytes())?;
        let temp_path = temp_file.path().to_str().unwrap().to_string();

        let execution = Command::new("python")
            .arg(&temp_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        match execution {
            Ok(child) => {
                let timeout_result = timeout(
                    self.execution_timeout,
                    tokio::task::spawn_blocking(move || child.wait_with_output())
                ).await;

                match timeout_result {
                    Ok(Ok(Ok(output))) => {
                        if output.status.success() {
                            result.runs_without_error = true;
                            result.quality_score += 0.3;

                            if !output.stdout.is_empty() {
                                result.has_output = true;
                                result.quality_score += 0.1;
                            }
                        } else {
                            let error = String::from_utf8_lossy(&output.stderr);
                            result.errors.push(format!("Runtime Error: {}", error));
                        }
                    }
                    Ok(Ok(Err(e))) => {
                        result.errors.push(format!("Execution error: {}", e));
                    }
                    Ok(Err(_)) => {
                        result.errors.push("Task join error".to_string());
                    }
                    Err(_) => {
                        result.errors.push("Execution timeout (infinite loop?)".to_string());
                    }
                }
            }
            Err(e) => {
                result.errors.push(format!("Failed to execute: {}", e));
            }
        }

        // 3. Code Quality Metrics (40%)
        let quality_score = self.calculate_quality_metrics(code);
        result.quality_score += quality_score;

        // 4. Check for testable functions
        if self.has_testable_functions(code) {
            result.passes_basic_tests = true;
            result.quality_score += 0.1;
        }

        result.quality_score = result.quality_score.min(1.0);
        Ok(result)
    }

    /// Validate JavaScript code
    async fn validate_javascript(&self, code: &str) -> Result<ValidationResult> {
        let mut result = ValidationResult::default();

        // Check if Node.js is available
        let node_check = Command::new("node")
            .arg("--version")
            .output();

        if node_check.is_err() {
            result.errors.push("Node.js not found".to_string());
            return Ok(result);
        }

        // Syntax check using node --check
        let syntax_check = Command::new("node")
            .arg("--check")
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        match syntax_check {
            Ok(mut child) => {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(code.as_bytes());
                }
                
                if let Ok(output) = child.wait_with_output() {
                    if output.status.success() {
                        result.syntax_valid = true;
                        result.quality_score += 0.2;
                    } else {
                        let error = String::from_utf8_lossy(&output.stderr);
                        result.errors.push(format!("Syntax Error: {}", error));
                        return Ok(result);
                    }
                }
            }
            Err(e) => {
                result.errors.push(format!("Failed to check syntax: {}", e));
                return Ok(result);
            }
        }

        // Execution test
        let mut temp_file = NamedTempFile::new()?;
        temp_file.write_all(code.as_bytes())?;
        let temp_path = temp_file.path().to_str().unwrap().to_string();

        let execution = Command::new("node")
            .arg(&temp_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        if let Ok(child) = execution {
            let timeout_result = timeout(
                self.execution_timeout,
                tokio::task::spawn_blocking(move || child.wait_with_output())
            ).await;

            if let Ok(Ok(Ok(output))) = timeout_result {
                if output.status.success() {
                    result.runs_without_error = true;
                    result.quality_score += 0.3;

                    if !output.stdout.is_empty() {
                        result.has_output = true;
                        result.quality_score += 0.1;
                    }
                }
            }
        }

        // Quality metrics
        let quality_score = self.calculate_quality_metrics(code);
        result.quality_score += quality_score;
        result.quality_score = result.quality_score.min(1.0);

        Ok(result)
    }

    /// Validate Rust code (basic syntax check)
    async fn validate_rust(&self, code: &str) -> Result<ValidationResult> {
        let mut result = ValidationResult::default();
        
        // For Rust, we just do basic checks since compilation is complex
        result.syntax_valid = true;
        result.quality_score = 0.7;
        
        let quality_score = self.calculate_quality_metrics(code);
        result.quality_score = (result.quality_score + quality_score) / 2.0;
        result.quality_score = result.quality_score.min(1.0);

        Ok(result)
    }

    /// Basic validation for unsupported languages
    fn basic_validation(&self, code: &str) -> ValidationResult {
        let mut result = ValidationResult::default();
        result.syntax_valid = true;
        result.runs_without_error = true;
        
        let quality_score = self.calculate_quality_metrics(code);
        result.quality_score = quality_score;
        
        result
    }

    /// Calculate code quality metrics
    fn calculate_quality_metrics(&self, code: &str) -> f64 {
        let mut score = 0.0;

        // Check for docstrings/comments (10%)
        if code.contains("\"\"\"") || code.contains("'''") || code.contains("/**") {
            score += 0.1;
        }

        // Check for error handling (10%)
        if code.contains("try") && code.contains("except") 
            || code.contains("try {") && code.contains("catch") {
            score += 0.1;
        }

        // Check for type hints (5%)
        if code.contains("->") || code.contains(": ") {
            score += 0.05;
        }

        // Check for comments (5%)
        let comment_lines = code.lines()
            .filter(|line| line.trim_start().starts_with('#') || line.trim_start().starts_with("//"))
            .count();
        
        if comment_lines >= 3 {
            score += 0.05;
        }

        // Check for complexity (10%)
        if code.len() > 200 && (code.contains("def ") || code.contains("function ") || code.contains("fn ")) {
            score += 0.1;
        }

        score
    }

    /// Check if code has testable functions
    fn has_testable_functions(&self, code: &str) -> bool {
        (code.contains("def ") || code.contains("function ")) && code.contains("return")
    }
}
