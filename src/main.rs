// Location: arpadata/src/main.rs

use actix_web::{web, App, HttpServer, middleware};
use actix_cors::Cors;
use std::sync::Arc;

use arpadata::{
    api::{configure_routes, handlers::AppState},
    clients::LMStudioClient,
    config::Config,
    database::{create_pool, JobRepository, SampleRepository},
    generators::CodeFactory,
    validators::CodeValidator,
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into())
        )
        .init();

    tracing::info!("🚀 Starting ArpaData Server...");

    // Load configuration
    let config = Config::from_env()
        .expect("Failed to load configuration");

    tracing::info!("📝 Configuration loaded");
    tracing::info!("   Database: {}", config.database.url);
    tracing::info!("   Server: {}:{}", config.server.host, config.server.port);
    tracing::info!("   LM Studio: {}", config.lm_studio.url);

    // Create database pool
    let pool = create_pool(&config.database.url)
        .await
        .expect("Failed to create database pool");
    
    tracing::info!("✅ Database connected");

    // Initialize repositories
    let job_repo = JobRepository::new(pool.clone());
    let sample_repo = SampleRepository::new(pool.clone());

    // Initialize clients
    let lm_client = LMStudioClient::new(
        config.lm_studio.url.clone(),
        config.lm_studio.timeout,
    );

    // Check LM Studio connection
    if lm_client.is_server_running().await {
        tracing::info!("✅ LM Studio connected");
    } else {
        tracing::warn!("⚠️  LM Studio not running at {}", config.lm_studio.url);
    }

    // Initialize validator
    let validator = CodeValidator::new(config.quality.execution_timeout);

    // Initialize code factory
    let code_factory = CodeFactory::new(
        lm_client.clone(),
        validator,
        job_repo,
        sample_repo,
    );

    // Create shared state
    let app_state = AppState {
        code_factory: web::Data::new(code_factory),
        lm_client: web::Data::new(lm_client),
    };

    let bind_addr = format!("{}:{}", config.server.host, config.server.port);
    
    tracing::info!("🌐 Server starting at http://{}", bind_addr);
    tracing::info!("📊 Dashboard: http://localhost:{}", config.server.port);
    tracing::info!("💬 Chat: http://localhost:{}/chat", config.server.port);
    
    // Start HTTP server
    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .configure(|cfg| configure_routes(cfg, app_state.clone()))
    })
    .bind(&bind_addr)?
    .run()
    .await
}
