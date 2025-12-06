# src/core/engine.py
import sqlite3
import json
import queue
from datetime import datetime
from pathlib import Path

class DataFactoryEngine:
    def __init__(self):
        self.db_path = Path("data/factory.db")
        self.job_queue = queue.Queue()
        self.init_database()
        
    def init_database(self):
        self.db_path.parent.mkdir(exist_ok=True)
        conn = sqlite3.connect(self.db_path)
        conn.execute('''CREATE TABLE IF NOT EXISTS jobs
                       (id TEXT PRIMARY KEY, config TEXT, status TEXT, 
                        created_at TEXT, completed_at TEXT, samples_count INTEGER)''')
        conn.execute('''CREATE TABLE IF NOT EXISTS samples
                       (id INTEGER PRIMARY KEY AUTOINCREMENT, job_id TEXT,
                        content TEXT, quality_score REAL, created_at TEXT)''')
        conn.commit()
        conn.close()
    
    def create_job(self, config):
        job_id = f"job_{int(datetime.now().timestamp())}"
        conn = sqlite3.connect(self.db_path)
        conn.execute("INSERT INTO jobs VALUES (?, ?, ?, ?, ?, ?)",
                    (job_id, json.dumps(config), "pending", 
                     datetime.now().isoformat(), None, 0))
        conn.commit()
        conn.close()
        self.job_queue.put((job_id, config))
        return job_id
    
    def get_job_status(self, job_id):
        conn = sqlite3.connect(self.db_path)
        cur = conn.execute("SELECT * FROM jobs WHERE id=?", (job_id,))
        row = cur.fetchone()
        conn.close()
        if row:
            return {"id": row[0], "status": row[2], "samples": row[5]}
        return None
    
    def save_samples(self, job_id, samples):
        conn = sqlite3.connect(self.db_path)
        for sample in samples:
            quality = self._check_quality(sample)
            conn.execute(
                "INSERT INTO samples (job_id, content, quality_score, created_at) VALUES (?, ?, ?, ?)",
                (job_id, sample, quality, datetime.now().isoformat())
            )
        
        count = len(samples)
        conn.execute(
            "UPDATE jobs SET samples_count = samples_count + ? WHERE id = ?",
            (count, job_id)
        )
        conn.commit()
        conn.close()
    
    def update_job_status(self, job_id, status):
        conn = sqlite3.connect(self.db_path)
        conn.execute(
            "UPDATE jobs SET status = ?, completed_at = ? WHERE id = ?",
            (status, datetime.now().isoformat(), job_id)
        )
        conn.commit()
        conn.close()
    
    def export_job(self, job_id, output_file):
        conn = sqlite3.connect(self.db_path)
        cur = conn.execute("SELECT content, quality_score FROM samples WHERE job_id = ?", (job_id,))
        samples = [{'content': row[0], 'quality': row[1]} for row in cur.fetchall()]
        conn.close()
        
        output_file.parent.mkdir(exist_ok=True)
        with open(output_file, 'w', encoding='utf-8') as f:
            json.dump(samples, f, indent=2, ensure_ascii=False)
        
        return str(output_file)
    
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
        if len(text) < 50:
            return 0.5
        return 0.85
