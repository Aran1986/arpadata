// Location: arpadata/src/core/types.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Python,
    JavaScript,
    Java,
    Cpp,
    CSharp,
    Go,
    Rust,
}

impl Language {
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Python => "py",
            Self::JavaScript => "js",
            Self::Java => "java",
            Self::Cpp => "cpp",
            Self::CSharp => "cs",
            Self::Go => "go",
            Self::Rust => "rs",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CodeType {
    Function,
    Class,
    Algorithm,
    Api,
    Test,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Complexity {
    Beginner,
    Intermediate,
    Advanced,
    Expert,
}

impl Complexity {
    pub fn price_per_1k(&self) -> f64 {
        match self {
            Self::Beginner => 2.0,
            Self::Intermediate => 5.0,
            Self::Advanced => 10.0,
            Self::Expert => 20.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeGenConfig {
    pub language: Language,
    #[serde(rename = "codeType")]
    pub code_type: CodeType,
    #[serde(rename = "minLines")]
    pub min_lines: u32,
    #[serde(rename = "maxLines")]
    pub max_lines: u32,
    pub variations: u32,
    pub complexity: Complexity,
    pub topic: String,
    #[serde(rename = "qualityThreshold", default = "default_quality_threshold")]
    pub quality_threshold: f64,
}

fn default_quality_threshold() -> f64 {
    0.70
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub syntax_valid: bool,
    pub runs_without_error: bool,
    pub has_output: bool,
    pub passes_basic_tests: bool,
    pub quality_score: f64,
    pub errors: Vec<String>,
}

impl Default for ValidationResult {
    fn default() -> Self {
        Self {
            syntax_valid: false,
            runs_without_error: false,
            has_output: false,
            passes_basic_tests: false,
            quality_score: 0.0,
            errors: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSample {
    pub content: String,
    pub lines: u32,
    pub tokens: u32,
    pub quality: f64,
    pub variation: u32,
    pub validation: ValidationResult,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JobStats {
    pub total_lines: u32,
    pub total_tokens: u32,
    pub avg_quality: f64,
    pub estimated_price: f64,
    pub syntax_errors: u32,
    pub runtime_errors: u32,
    pub success_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    pub config: CodeGenConfig,
    pub status: JobStatus,
    pub progress: u8,
    pub message: String,
    pub results: Vec<CodeSample>,
    pub stats: JobStats,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl Job {
    pub fn new(config: CodeGenConfig) -> Self {
        Self {
            id: Uuid::new_v4(),
            config,
            status: JobStatus::Pending,
            progress: 0,
            message: "Job created".to_string(),
            results: Vec::new(),
            stats: JobStats::default(),
            created_at: Utc::now(),
            completed_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LMStudioRequest {
    pub messages: Vec<ChatMessage>,
    pub max_tokens: u32,
    pub temperature: f64,
}

#[derive(Debug, Deserialize)]
pub struct LMStudioResponse {
    pub choices: Vec<LMStudioChoice>,
}

#[derive(Debug, Deserialize)]
pub struct LMStudioChoice {
    pub message: ChatMessage,
}
