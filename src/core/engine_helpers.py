# src/core/engine_helpers.py
import sqlite3
import json
from pathlib import Path
from datetime import datetime

def add_engine_methods():
    # این متدها باید به کلاس DataFactoryEngine اضافه شوند
    pass

# متد برای save_samples
def save_samples(self, job_id, samples):
    conn = sqlite3.connect(self.db_path)
    for sample in samples:
        quality = self._check_quality(sample)
        conn.execute(
            "INSERT INTO samples (job_id, content, quality_score, created_at) VALUES (?, ?, ?, ?)",
            (job_id, sample, quality, datetime.now().isoformat())
        )
    
    # Update job samples count
    count = len(samples)
    conn.execute(
        "UPDATE jobs SET samples_count = samples_count + ? WHERE id = ?",
        (count, job_id)
    )
    conn.commit()
    conn.close()

# متد برای update_job_status  
def update_job_status(self, job_id, status):
    conn = sqlite3.connect(self.db_path)
    conn.execute(
        "UPDATE jobs SET status = ?, completed_at = ? WHERE id = ?",
        (status, datetime.now().isoformat(), job_id)
    )
    conn.commit()
    conn.close()

# متد برای export
def export_job(self, job_id, output_file):
    conn = sqlite3.connect(self.db_path)
    cur = conn.execute("SELECT content, quality_score FROM samples WHERE job_id = ?", (job_id,))
    samples = [{'content': row[0], 'quality': row[1]} for row in cur.fetchall()]
    conn.close()
    
    with open(output_file, 'w', encoding='utf-8') as f:
        json.dump(samples, f, indent=2, ensure_ascii=False)
    
    return str(output_file)

# متد برای stats
def get_total_jobs(self):
    conn = sqlite3.connect(self.db_path)
    cur = conn.execute("SELECT COUNT(*) FROM jobs")
    count = cur.fetchone()[0]
    conn.close()
    return count

def get_completed_jobs(self):
    conn = sqlite3.connect(self.db_path)
    cur = conn.execute("SELECT COUNT(*) FROM jobs WHERE status = 'completed'")
    count = cur.fetchone()[0]
    conn.close()
    return count

def _check_quality(self, text):
    # Simple quality check
    if len(text) < 50:
        return 0.5
    return 0.85
