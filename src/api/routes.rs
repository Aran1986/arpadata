// Location: arpadata/src/api/routes.rs

use actix_web::web;
use actix_files::Files;

use super::handlers::{self, AppState};

pub fn configure_routes(cfg: &mut web::ServiceConfig, state: AppState) {
    cfg
        .app_data(web::Data::new(state.code_factory.clone()))
        .app_data(web::Data::new(state.lm_client.clone()))
        .app_data(web::Data::new(state.clone()))
        // Health check
        .route("/health", web::get().to(handlers::health_check))
        
        // Code generation endpoints
        .route("/generate", web::post().to(handlers::generate_code))
        .route("/generate/status/{job_id}", web::get().to(handlers::get_job_status))
        .route("/generate/download/{job_id}", web::get().to(handlers::download_package))
        
        // LM Studio endpoints
        .route("/lm_studio/status", web::get().to(handlers::lm_studio_status))
        .route("/chat", web::post().to(handlers::chat))
        .route("/clear", web::post().to(handlers::clear_chat))
        .route("/info", web::get().to(handlers::model_info))
        
        // Static files (HTML templates)
        .service(Files::new("/static", "./static"))
        .service(Files::new("/templates", "./templates"));
}
