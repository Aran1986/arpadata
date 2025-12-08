// Location: arpadata/src/config.rs

use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub lm_studio: LMStudioConfig,
    pub quality: QualityConfig,
    pub worker: WorkerConfig,
    pub pricing: PricingConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LMStudioConfig {
    pub url: String,
    pub timeout: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QualityConfig {
    pub threshold: f64,
    pub execution_timeout: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WorkerConfig {
    pub default_workers: usize,
    pub max_workers: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PricingConfig {
    pub beginner: f64,
    pub intermediate: f64,
    pub advanced: f64,
    pub expert: f64,
}

impl Config {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        dotenv::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/factory.db".to_string());

        let host = env::var("HOST")
            .unwrap_or_else(|_| "0.0.0.0".to_string());

        let port = env::var("PORT")
            .unwrap_or_else(|_| "5001".to_string())
            .parse()
            .unwrap_or(5001);

        let lm_studio_url = env::var("LM_STUDIO_URL")
            .unwrap_or_else(|_| "http://localhost:1234".to_string());

        let lm_studio_timeout = env::var("LM_STUDIO_TIMEOUT")
            .unwrap_or_else(|_| "90".to_string())
            .parse()
            .unwrap_or(90);

        let quality_threshold = env::var("QUALITY_THRESHOLD")
            .unwrap_or_else(|_| "0.70".to_string())
            .parse()
            .unwrap_or(0.70);

        let code_execution_timeout = env::var("CODE_EXECUTION_TIMEOUT")
            .unwrap_or_else(|_| "5".to_string())
            .parse()
            .unwrap_or(5);

        let default_workers = env::var("DEFAULT_WORKERS")
            .unwrap_or_else(|_| "2".to_string())
            .parse()
            .unwrap_or(2);

        let max_workers = env::var("MAX_WORKERS")
            .unwrap_or_else(|_| "8".to_string())
            .parse()
            .unwrap_or(8);

        Ok(Self {
            database: DatabaseConfig {
                url: database_url,
            },
            server: ServerConfig {
                host,
                port,
            },
            lm_studio: LMStudioConfig {
                url: lm_studio_url,
                timeout: lm_studio_timeout,
            },
            quality: QualityConfig {
                threshold: quality_threshold,
                execution_timeout: code_execution_timeout,
            },
            worker: WorkerConfig {
                default_workers,
                max_workers,
            },
            pricing: PricingConfig {
                beginner: env::var("PRICE_CODE_BEGINNER")
                    .unwrap_or_else(|_| "2.0".to_string())
                    .parse()
                    .unwrap_or(2.0),
                intermediate: env::var("PRICE_CODE_INTERMEDIATE")
                    .unwrap_or_else(|_| "5.0".to_string())
                    .parse()
                    .unwrap_or(5.0),
                advanced: env::var("PRICE_CODE_ADVANCED")
                    .unwrap_or_else(|_| "10.0".to_string())
                    .parse()
                    .unwrap_or(10.0),
                expert: env::var("PRICE_CODE_EXPERT")
                    .unwrap_or_else(|_| "20.0".to_string())
                    .parse()
                    .unwrap_or(20.0),
            },
        })
    }
}
