// Location: arpadata/src/clients/lm_studio.rs

use reqwest::{Client, StatusCode};
use serde_json::json;
use std::time::Duration;

use crate::core::error::{AppError, Result};
use crate::core::types::{ChatMessage, LMStudioRequest, LMStudioResponse};

pub struct LMStudioClient {
    client: Client,
    base_url: String,
    timeout: Duration,
}

impl LMStudioClient {
    pub fn new(base_url: String, timeout_secs: u64) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .build()
            .unwrap();

        Self {
            client,
            base_url,
            timeout: Duration::from_secs(timeout_secs),
        }
    }

    /// Check if LM Studio server is running
    pub async fn is_server_running(&self) -> bool {
        let url = format!("{}/v1/models", self.base_url);
        
        match self.client.get(&url).send().await {
            Ok(response) => response.status().is_success(),
            Err(_) => false,
        }
    }

    /// Get loaded models from LM Studio
    pub async fn get_loaded_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/v1/models", self.base_url);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::LMStudioConnection(
                "Failed to get models".to_string()
            ));
        }

        let data: serde_json::Value = response.json().await?;
        
        let models = data["data"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|m| m["id"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();

        Ok(models)
    }

    /// Generate code using chat completion
    pub async fn generate_code(
        &self,
        prompt: &str,
        max_tokens: u32,
        temperature: f64,
    ) -> Result<String> {
        if !self.is_server_running().await {
            return Err(AppError::LMStudioConnection(
                "LM Studio is not running".to_string()
            ));
        }

        let url = format!("{}/v1/chat/completions", self.base_url);

        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are an expert programmer. Generate COMPLETE, WORKING code that EXACTLY meets requirements.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ];

        let request = LMStudioRequest {
            messages,
            max_tokens,
            temperature,
        };

        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::LMStudioConnection(
                format!("Request failed with status: {}", response.status())
            ));
        }

        let data: LMStudioResponse = response.json().await?;

        if let Some(choice) = data.choices.first() {
            Ok(choice.message.content.clone())
        } else {
            Err(AppError::LMStudioConnection(
                "No response from model".to_string()
            ))
        }
    }

    /// Chat with conversation history
    pub async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        max_tokens: u32,
        temperature: f64,
    ) -> Result<String> {
        if !self.is_server_running().await {
            return Err(AppError::LMStudioConnection(
                "LM Studio is not running".to_string()
            ));
        }

        let url = format!("{}/v1/chat/completions", self.base_url);

        let request = LMStudioRequest {
            messages,
            max_tokens,
            temperature,
        };

        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::LMStudioConnection(
                format!("Chat failed with status: {}", response.status())
            ));
        }

        let data: LMStudioResponse = response.json().await?;

        if let Some(choice) = data.choices.first() {
            Ok(choice.message.content.clone())
        } else {
            Err(AppError::LMStudioConnection(
                "No response from model".to_string()
            ))
        }
    }

    /// Get model info
    pub async fn get_model_info(&self) -> Result<serde_json::Value> {
        let models = self.get_loaded_models().await?;
        
        Ok(json!({
            "loaded": !models.is_empty(),
            "models": models,
            "server": "LM Studio"
        }))
    }
}
