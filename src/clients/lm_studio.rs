// Location: arpadata/src/clients/lm_studio.rs

use reqwest::Client;
use serde_json::json;
use std::time::Duration;

use crate::core::error::{AppError, Result};
use crate::core::types::{ChatMessage, LMStudioResponse};

#[derive(Clone)]
pub struct LMStudioClient {
    client: Client,
    base_url: String,
}

impl LMStudioClient {
    pub fn new(base_url: String, timeout_secs: u64) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .connect_timeout(Duration::from_secs(10))
            .pool_idle_timeout(Duration::from_secs(90))
            .tcp_keepalive(Duration::from_secs(60))
            .danger_accept_invalid_certs(true)
            .no_proxy()
            .build()
            .unwrap();

        Self {
            client,
            base_url,
        }
    }

    pub async fn is_server_running(&self) -> bool {
        let url = format!("{}/v1/models", self.base_url);
        
        tracing::debug!("Testing LM Studio at: {}", url);
        
        match tokio::time::timeout(
            Duration::from_secs(5),
            self.client
                .get(&url)
                .header("Accept", "application/json")
                .send()
        ).await {
            Ok(Ok(response)) => {
                let status = response.status();
                let is_ok = status.is_success();
                tracing::info!("LM Studio response: status={}, ok={}", status, is_ok);
                
                if is_ok {
                    match response.text().await {
                        Ok(body) => tracing::debug!("Response body: {}", body),
                        Err(e) => tracing::warn!("Could not read body: {}", e),
                    }
                }
                
                is_ok
            },
            Ok(Err(e)) => {
                tracing::error!("LM Studio connection error: {}", e);
                tracing::error!("Error kind: {:?}", e);
                false
            },
            Err(_) => {
                tracing::error!("LM Studio timeout after 5 seconds");
                false
            }
        }
    }

    pub async fn get_loaded_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/v1/models", self.base_url);
        
        tracing::info!("Fetching models from: {}", url);
        
        let response = self.client
            .get(&url)
            .header("Accept", "application/json")
            .timeout(Duration::from_secs(10))
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(AppError::LMStudioConnection(
                format!("Failed to get models: {}", response.status())
            ));
        }

        let data: serde_json::Value = response.json().await?;
        
        let models: Vec<String> = data["data"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|m| m["id"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();

        tracing::info!("Found {} models: {:?}", models.len(), models);
        Ok(models)
    }

    pub async fn generate_code(
        &self,
        prompt: &str,
        max_tokens: u32,
        temperature: f64,
    ) -> Result<String> {
        tracing::info!("Starting code generation...");
        tracing::info!("Prompt length: {} chars", prompt.len());
        
        if !self.is_server_running().await {
            let err = "LM Studio is not running or not accessible";
            tracing::error!("{}", err);
            return Err(AppError::LMStudioConnection(err.to_string()));
        }

        tracing::info!("✅ LM Studio is accessible, sending generation request...");

        let url = format!("{}/v1/chat/completions", self.base_url);

        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are an expert programmer. Generate COMPLETE, WORKING code.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ];

        let request_body = json!({
            "messages": messages,
            "max_tokens": max_tokens,
            "temperature": temperature,
            "stream": false
        });

        tracing::info!("POST {}", url);
        tracing::debug!("Body: {}", serde_json::to_string_pretty(&request_body).unwrap());

        let response = tokio::time::timeout(
            Duration::from_secs(180),
            self.client
                .post(&url)
                .header("Content-Type", "application/json")
                .header("Accept", "application/json")
                .json(&request_body)
                .send()
        ).await
        .map_err(|_| {
            tracing::error!("Request timeout after 180 seconds");
            AppError::LMStudioConnection("Request timeout".to_string())
        })?
        .map_err(|e| {
            tracing::error!("Request error: {}", e);
            AppError::LMStudioConnection(format!("Request failed: {}", e))
        })?;

        let status = response.status();
        tracing::info!("✅ Got response: status={}", status);

        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            tracing::error!("Error response: {}", error_text);
            return Err(AppError::LMStudioConnection(
                format!("Request failed with status {}: {}", status, error_text)
            ));
        }

        let response_text = response.text().await
            .map_err(|e| {
                tracing::error!("Failed to read response text: {}", e);
                AppError::LMStudioConnection(format!("Failed to read response: {}", e))
            })?;

        tracing::debug!("Response length: {} bytes", response_text.len());

        let data: LMStudioResponse = serde_json::from_str(&response_text)
            .map_err(|e| {
                tracing::error!("Failed to parse JSON: {}", e);
                tracing::error!("Response was: {}", response_text);
                AppError::LMStudioConnection(format!("Failed to parse response: {}", e))
            })?;

        if let Some(choice) = data.choices.first() {
            let content_len = choice.message.content.len();
            tracing::info!("✅ Generated {} characters of code", content_len);
            Ok(choice.message.content.clone())
        } else {
            tracing::error!("No choices in response");
            Err(AppError::LMStudioConnection("No response from model".to_string()))
        }
    }

    pub async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        max_tokens: u32,
        temperature: f64,
    ) -> Result<String> {
        if !self.is_server_running().await {
            return Err(AppError::LMStudioConnection("LM Studio is not running".to_string()));
        }

        let url = format!("{}/v1/chat/completions", self.base_url);

        let request_body = json!({
            "messages": messages,
            "max_tokens": max_tokens,
            "temperature": temperature,
            "stream": false
        });

        let response = self.client
            .post(&url)
            .json(&request_body)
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
            Err(AppError::LMStudioConnection("No response from model".to_string()))
        }
    }

    pub async fn get_model_info(&self) -> Result<serde_json::Value> {
        let models = self.get_loaded_models().await?;
        
        Ok(json!({
            "loaded": !models.is_empty(),
            "models": models,
            "server": "LM Studio"
        }))
    }
}
