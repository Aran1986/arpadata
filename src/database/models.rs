// Location: arpadata/src/database/models.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::core::types::JobStatus;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct JobRow {
    pub id: String,
    pub config: String,
    pub status: String,
    pub progress: i32,
    pub message: String,
    pub created_at: String,
    pub completed_at: Option<String>,
}

impl JobRow {
    pub fn parse_id(&self) -> Result<Uuid, uuid::Error> {
        Uuid::parse_str(&self.id)
    }

    pub fn parse_created_at(&self) -> Result<DateTime<Utc>, chrono::ParseError> {
        DateTime::parse_from_rfc3339(&self.created_at)
            .map(|dt| dt.with_timezone(&Utc))
    }

    pub fn parse_completed_at(&self) -> Option<Result<DateTime<Utc>, chrono::ParseError>> {
        self.completed_at.as_ref().map(|s| {
            DateTime::parse_from_rfc3339(s)
                .map(|dt| dt.with_timezone(&Utc))
        })
    }

    pub fn parse_status(&self) -> Result<JobStatus, String> {
        match self.status.as_str() {
            "pending" => Ok(JobStatus::Pending),
            "running" => Ok(JobStatus::Running),
            "completed" => Ok(JobStatus::Completed),
            "failed" => Ok(JobStatus::Failed),
            _ => Err(format!("Unknown status: {}", self.status)),
        }
    }
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct SampleRow {
    pub id: i64,
    pub job_id: String,
    pub content: String,
    pub lines: i32,
    pub tokens: i32,
    pub quality: f64,
    pub variation: i32,
    pub validation_result: String,
    pub created_at: String,
}

impl SampleRow {
    pub fn parse_job_id(&self) -> Result<Uuid, uuid::Error> {
        Uuid::parse_str(&self.job_id)
    }

    pub fn parse_created_at(&self) -> Result<DateTime<Utc>, chrono::ParseError> {
        DateTime::parse_from_rfc3339(&self.created_at)
            .map(|dt| dt.with_timezone(&Utc))
    }
}
