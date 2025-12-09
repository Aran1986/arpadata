// Location: arpadata/src/database/repository.rs

use uuid::Uuid;

use crate::core::error::Result;
use crate::core::types::{Job, JobStatus, CodeSample};
use super::models::{JobRow, SampleRow};
use super::DbPool;

pub struct JobRepository {
    pool: DbPool,
}

impl JobRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn create_job(&self, job: &Job) -> Result<()> {
        let config_json = serde_json::to_string(&job.config)?;
        let status_str = format!("{:?}", job.status).to_lowercase();

        sqlx::query(
            r#"
            INSERT INTO jobs (id, config, status, progress, message, created_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(job.id.to_string())
        .bind(config_json)
        .bind(status_str)
        .bind(job.progress as i32)
        .bind(&job.message)
        .bind(job.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_job(&self, job_id: Uuid) -> Result<Option<JobRow>> {
        let row = sqlx::query_as::<_, JobRow>(
            "SELECT * FROM jobs WHERE id = ?"
        )
        .bind(job_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn update_job_status(
        &self,
        job_id: Uuid,
        status: JobStatus,
        progress: u8,
        message: &str,
    ) -> Result<()> {
        let status_str = format!("{:?}", status).to_lowercase();

        sqlx::query(
            r#"
            UPDATE jobs 
            SET status = ?, progress = ?, message = ?
            WHERE id = ?
            "#
        )
        .bind(status_str)
        .bind(progress as i32)
        .bind(message)
        .bind(job_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn complete_job(&self, job_id: Uuid) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE jobs 
            SET status = 'completed', 
                progress = 100, 
                completed_at = ?
            WHERE id = ?
            "#
        )
        .bind(chrono::Utc::now().to_rfc3339())
        .bind(job_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn fail_job(&self, job_id: Uuid, error: &str) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE jobs 
            SET status = 'failed', 
                message = ?,
                completed_at = ?
            WHERE id = ?
            "#
        )
        .bind(error)
        .bind(chrono::Utc::now().to_rfc3339())
        .bind(job_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_jobs(&self) -> Result<Vec<JobRow>> {
        let rows = sqlx::query_as::<_, JobRow>(
            "SELECT * FROM jobs ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn count_jobs(&self) -> Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM jobs"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }

    pub async fn count_completed_jobs(&self) -> Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM jobs WHERE status = 'completed'"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }
}

pub struct SampleRepository {
    pool: DbPool,
}

impl SampleRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn save_sample(&self, job_id: Uuid, sample: &CodeSample) -> Result<()> {
        let validation_json = serde_json::to_string(&sample.validation)?;

        sqlx::query(
            r#"
            INSERT INTO samples (job_id, content, lines, tokens, quality, variation, validation_result, created_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(job_id.to_string())
        .bind(&sample.content)
        .bind(sample.lines as i32)
        .bind(sample.tokens as i32)
        .bind(sample.quality)
        .bind(sample.variation as i32)
        .bind(validation_json)
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_job_samples(&self, job_id: Uuid) -> Result<Vec<SampleRow>> {
        let rows = sqlx::query_as::<_, SampleRow>(
            "SELECT * FROM samples WHERE job_id = ? ORDER BY variation"
        )
        .bind(job_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn delete_job_samples(&self, job_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM samples WHERE job_id = ?")
            .bind(job_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn count_samples(&self) -> Result<i64> {
        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM samples"
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }
}
