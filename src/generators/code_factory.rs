// Location: arpadata/src/generators/code_factory.rs

use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use uuid::Uuid;

use crate::core::error::{AppError, Result};
use crate::core::types::{Job, JobStatus, CodeSample, CodeGenConfig};
use crate::clients::LMStudioClient;
use crate::validators::CodeValidator;
use crate::generators::PromptBuilder;
use crate::database::repository::{JobRepository, SampleRepository};

pub struct CodeFactory {
    lm_client: Arc<LMStudioClient>,
    validator: Arc<CodeValidator>,
    job_repo: Arc<JobRepository>,
    sample_repo: Arc<SampleRepository>,
    jobs: Arc<RwLock<HashMap<Uuid, Job>>>,
}

impl CodeFactory {
    pub fn new(
        lm_client: LMStudioClient,
        validator: CodeValidator,
        job_repo: JobRepository,
        sample_repo: SampleRepository,
    ) -> Self {
        Self {
            lm_client: Arc::new(lm_client),
            validator: Arc::new(validator),
            job_repo: Arc::new(job_repo),
            sample_repo: Arc::new(sample_repo),
            jobs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_job(&self, config: CodeGenConfig) -> Result<Uuid> {
        let job = Job::new(config);
        let job_id = job.id;
        self.job_repo.create_job(&job).await?;
        let mut jobs = self.jobs.write().await;
        jobs.insert(job_id, job);
        Ok(job_id)
    }

    pub async fn get_job_status(&self, job_id: Uuid) -> Result<Job> {
        let jobs = self.jobs.read().await;
        jobs.get(&job_id)
            .cloned()
            .ok_or_else(|| AppError::JobNotFound(job_id))
    }

    pub async fn generate_code(&self, job_id: Uuid) -> Result<()> {
        if !self.lm_client.is_server_running().await {
            let error_msg = "LM Studio is not running";
            self.update_job_progress(job_id, JobStatus::Failed, 0, error_msg).await?;
            self.job_repo.fail_job(job_id, error_msg).await?;
            return Err(AppError::LMStudioConnection(error_msg.to_string()));
        }

        let job = {
            let jobs = self.jobs.read().await;
            jobs.get(&job_id).cloned().ok_or_else(|| AppError::JobNotFound(job_id))?
        };

        self.update_job_progress(job_id, JobStatus::Running, 5, "Starting...").await?;

        let config = &job.config;
        let variations = config.variations;
        let quality_threshold = config.quality_threshold;

        let mut results = Vec::new();
        let mut syntax_errors = 0u32;
        let mut runtime_errors = 0u32;

        for i in 0..variations {
            let progress = 10 + (i * 70 / variations) as u8;
            let message = format!("Generating variation {}/{}...", i + 1, variations);
            self.update_job_progress(job_id, JobStatus::Running, progress, &message).await?;

            let prompt = PromptBuilder::build_prompt(config, i);
            
            tracing::info!("🔄 Generating variation {}/{}", i + 1, variations);

            let code = match self.lm_client
                .generate_code(&prompt, 3000, 0.7 + (i as f64 * 0.05))
                .await
            {
                Ok(c) => {
                    tracing::info!("✅ Got {} chars from LM Studio", c.len());
                    c
                },
                Err(e) => {
                    tracing::error!("❌ LM Studio error: {}", e);
                    continue;
                }
            };

            let cleaned_code = PromptBuilder::clean_code_response(&code);
            
            tracing::info!("📝 Cleaned code: {} chars, {} lines", 
                cleaned_code.len(), 
                cleaned_code.lines().count()
            );

            let validation_progress = progress + 10;
            let validation_msg = format!("Validating variation {}/{}...", i + 1, variations);
            self.update_job_progress(job_id, JobStatus::Running, validation_progress, &validation_msg).await?;

            let validation = match self.validator
                .validate_code(&cleaned_code, &config.language)
                .await
            {
                Ok(v) => {
                    tracing::info!("✅ Validation: syntax={}, runtime={}, quality={:.2}", 
                        v.syntax_valid, v.runs_without_error, v.quality_score);
                    v
                },
                Err(e) => {
                    tracing::error!("❌ Validation error: {}", e);
                    continue;
                }
            };

            if !validation.syntax_valid {
                syntax_errors += 1;
                tracing::warn!("⚠️ Syntax errors found");
            }
            if !validation.runs_without_error {
                runtime_errors += 1;
                tracing::warn!("⚠️ Runtime errors found");
            }

            let lines = cleaned_code.lines().count() as u32;
            let tokens = self.estimate_tokens(&cleaned_code);
            let quality = self.calculate_quality(&cleaned_code, &validation, config);

            tracing::info!("📊 Quality score: {:.2} (threshold: {:.2})", quality, quality_threshold);

            // ⭐ تغییر مهم: همه کدها رو ذخیره کن حتی اگر quality پایین باشه
            let sample = CodeSample {
                content: cleaned_code.clone(),
                lines,
                tokens,
                quality,
                variation: i + 1,
                validation: validation.clone(),
            };

            self.sample_repo.save_sample(job_id, &sample).await?;
            results.push(sample);

            if quality >= quality_threshold {
                tracing::info!("✅ Variation {} PASSED quality check", i + 1);
            } else {
                tracing::warn!("⚠️ Variation {} BELOW quality threshold but still saved", i + 1);
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        tracing::info!("🎯 Total results: {} (passed threshold: {})", 
            results.len(),
            results.iter().filter(|r| r.quality >= quality_threshold).count()
        );

        let stats = if !results.is_empty() {
            let total_lines: u32 = results.iter().map(|r| r.lines).sum();
            let total_tokens: u32 = results.iter().map(|r| r.tokens).sum();
            let avg_quality = results.iter().map(|r| r.quality).sum::<f64>() / results.len() as f64;
            let price = self.calculate_price(results.len(), &config.complexity);
            let success_rate = (results.len() as f64 / variations as f64) * 100.0;

            crate::core::types::JobStats {
                total_lines,
                total_tokens,
                avg_quality,
                estimated_price: price,
                syntax_errors,
                runtime_errors,
                success_rate,
            }
        } else {
            crate::core::types::JobStats::default()
        };

        {
            let mut jobs = self.jobs.write().await;
            if let Some(job) = jobs.get_mut(&job_id) {
                job.status = JobStatus::Completed;
                job.progress = 100;
                job.message = format!("Generated {}/{} variations", results.len(), variations);
                job.results = results;
                job.stats = stats;
                job.completed_at = Some(chrono::Utc::now());
            }
        }

        self.job_repo.complete_job(job_id).await?;
        Ok(())
    }

    async fn update_job_progress(
        &self,
        job_id: Uuid,
        status: JobStatus,
        progress: u8,
        message: &str,
    ) -> Result<()> {
        {
            let mut jobs = self.jobs.write().await;
            if let Some(job) = jobs.get_mut(&job_id) {
                job.status = status.clone();
                job.progress = progress;
                job.message = message.to_string();
            }
        }
        self.job_repo.update_job_status(job_id, status, progress, message).await?;
        Ok(())
    }

    fn estimate_tokens(&self, code: &str) -> u32 {
        (code.len() / 4) as u32
    }

    fn calculate_quality(
        &self,
        code: &str,
        validation: &crate::core::types::ValidationResult,
        config: &CodeGenConfig,
    ) -> f64 {
        let execution_score = validation.quality_score * 0.5;
        let lines = code.lines().count() as u32;
        let line_score = if lines >= config.min_lines && lines <= config.max_lines {
            0.3
        } else if lines >= (config.min_lines as f64 * 0.7) as u32 {
            0.15
        } else {
            0.0
        };
        let mut structure_score = 0.0;
        if code.contains("def ") || code.contains("function") {
            structure_score += 0.1;
        }
        if code.contains("class ") {
            structure_score += 0.05;
        }
        if code.contains("import") || code.contains("from") {
            structure_score += 0.05;
        }
        let total = execution_score + line_score + structure_score;
        total.min(1.0)
    }

    fn calculate_price(&self, sample_count: usize, complexity: &crate::core::types::Complexity) -> f64 {
        let price_per_1k = complexity.price_per_1k();
        (sample_count as f64 / 1000.0) * price_per_1k
    }

    pub async fn create_download_package(&self, job_id: Uuid) -> Result<Vec<u8>> {
        use std::io::Write;
        use zip::write::FileOptions;

        let job = self.get_job_status(job_id).await?;

        if job.status != JobStatus::Completed {
            return Err(AppError::InvalidConfig("Job not completed".to_string()));
        }

        let mut zip_buffer = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut zip_buffer));
            let options = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

            for result in &job.results {
                let quality_mark = if result.quality >= job.config.quality_threshold {
                    "PASS"
                } else {
                    "LOW_QUALITY"
                };
                let filename = format!("variation_{}_{}.{}", result.variation, quality_mark, job.config.language.extension());
                zip.start_file(filename, options)?;
                zip.write_all(result.content.as_bytes())?;
            }

            let metadata = serde_json::to_string_pretty(&serde_json::json!({
                "job_id": job.id,
                "config": job.config,
                "stats": job.stats,
                "generated_at": job.created_at,
            }))?;
            zip.start_file("metadata.json", options)?;
            zip.write_all(metadata.as_bytes())?;

            let readme = format!(
                r#"# Code Generation Report

Job ID: {}
Generated: {}

## Configuration
- Language: {:?}
- Type: {:?}
- Topic: {}
- Complexity: {:?}

## Statistics
- Total Lines: {}
- Total Tokens: {}
- Average Quality: {:.1}%
- Success Rate: {:.1}%
- Estimated Value: ${:.2}

## Quality Breakdown
- Syntax Errors: {}
- Runtime Errors: {}
- Total Outputs: {}/{}
"#,
                job.id, job.created_at, job.config.language, job.config.code_type,
                job.config.topic, job.config.complexity, job.stats.total_lines,
                job.stats.total_tokens, job.stats.avg_quality * 100.0,
                job.stats.success_rate, job.stats.estimated_price,
                job.stats.syntax_errors, job.stats.runtime_errors,
                job.results.len(), job.config.variations
            );
            zip.start_file("README.md", options)?;
            zip.write_all(readme.as_bytes())?;
            zip.finish()?;
        }
        Ok(zip_buffer)
    }
}
