// Location: arpadata/src/api/handlers.rs

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::core::error::Result;
use crate::core::types::CodeGenConfig;
use crate::generators::CodeFactory;
use crate::clients::LMStudioClient;

#[derive(Clone)]
pub struct AppState {
    pub code_factory: web::Data<CodeFactory>,
    pub lm_client: web::Data<LMStudioClient>,
}

/// Health check endpoint
pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "arpadata"
    }))
}

/// Generate code endpoint
#[derive(Deserialize)]
pub struct GenerateRequest {
    #[serde(flatten)]
    config: CodeGenConfig,
}

#[derive(Serialize)]
pub struct GenerateResponse {
    success: bool,
    job_id: Option<String>,
    error: Option<String>,
}

pub async fn generate_code(
    state: web::Data<AppState>,
    req: web::Json<GenerateRequest>,
) -> Result<HttpResponse> {
    let config = req.into_inner().config;

    // Validate config
    if config.variations == 0 || config.variations > 10 {
        return Ok(HttpResponse::BadRequest().json(GenerateResponse {
            success: false,
            job_id: None,
            error: Some("Variations must be between 1 and 10".to_string()),
        }));
    }

    if config.min_lines > config.max_lines {
        return Ok(HttpResponse::BadRequest().json(GenerateResponse {
            success: false,
            job_id: None,
            error: Some("min_lines must be less than max_lines".to_string()),
        }));
    }

    // Create job
    let job_id = state.code_factory.create_job(config).await?;

    // Start generation in background
    let factory = state.code_factory.clone();
    tokio::spawn(async move {
        if let Err(e) = factory.generate_code(job_id).await {
            tracing::error!("Code generation failed for job {}: {}", job_id, e);
        }
    });

    Ok(HttpResponse::Ok().json(GenerateResponse {
        success: true,
        job_id: Some(job_id.to_string()),
        error: None,
    }))
}

/// Get job status endpoint
pub async fn get_job_status(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let job_id = Uuid::parse_str(&path.into_inner())
        .map_err(|_| crate::core::error::AppError::InvalidConfig("Invalid job ID".to_string()))?;

    let job = state.code_factory.get_job_status(job_id).await?;

    Ok(HttpResponse::Ok().json(job))
}

/// Download generated code package
pub async fn download_package(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let job_id = Uuid::parse_str(&path.into_inner())
        .map_err(|_| crate::core::error::AppError::InvalidConfig("Invalid job ID".to_string()))?;

    let zip_data = state.code_factory.create_download_package(job_id).await?;

    Ok(HttpResponse::Ok()
        .content_type("application/zip")
        .append_header((
            "Content-Disposition",
            format!("attachment; filename=\"generated_code_{}.zip\"", &job_id.to_string()[..8]),
        ))
        .body(zip_data))
}

/// LM Studio status endpoint
pub async fn lm_studio_status(state: web::Data<AppState>) -> Result<HttpResponse> {
    let running = state.lm_client.is_server_running().await;
    let models = if running {
        state.lm_client.get_loaded_models().await.unwrap_or_default()
    } else {
        vec![]
    };

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "running": running,
        "models": models
    })))
}

/// Chat with LM Studio
#[derive(Deserialize)]
pub struct ChatRequest {
    message: String,
}

#[derive(Serialize)]
pub struct ChatResponse {
    response: String,
}

pub async fn chat(
    state: web::Data<AppState>,
    req: web::Json<ChatRequest>,
) -> Result<HttpResponse> {
    let messages = vec![
        crate::core::types::ChatMessage {
            role: "user".to_string(),
            content: req.message.clone(),
        },
    ];

    let response = state.lm_client.chat(messages, 500, 0.7).await?;

    Ok(HttpResponse::Ok().json(ChatResponse { response }))
}

/// Clear chat history (stub for now)
pub async fn clear_chat() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "success": true
    }))
}

/// Get model info
pub async fn model_info(state: web::Data<AppState>) -> Result<HttpResponse> {
    let info = state.lm_client.get_model_info().await?;
    Ok(HttpResponse::Ok().json(info))
}
