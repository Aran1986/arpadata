# test.py
from src.core.engine import DataFactoryEngine
from src.workers.generator import WorkerPool
from config import Config
import time

def test_system():
    print("🧪 Testing ArpaData Factory...")
    
    Config.init_dirs()
    engine = DataFactoryEngine()
    
    # Create test job
    job_config = {
        'model': 'TinyLlama/TinyLlama-1.1B-Chat-v1.0',
        'count': 5,
        'type': 'text',
        'topic': 'artificial intelligence',
        'prompt_template': 'Write a short paragraph about: '
    }
    
    job_id = engine.create_job(job_config)
    print(f"✅ Job created: {job_id}")
    
    # Start worker
    worker_pool = WorkerPool(num_workers=1, model_name=job_config['model'])
    worker_pool.start(engine.job_queue, engine)
    print("✅ Worker started")
    
    # Wait for completion
    print("⏳ Waiting for completion...")
    while True:
        status = engine.get_job_status(job_id)
        if status and status['status'] == 'completed':
            print(f"✅ Completed! {status['samples']} samples generated")
            break
        time.sleep(1)
    
    # Export
    output_file = Config.OUTPUT_DIR / f"test_{job_id}.json"
    engine.export_job(job_id, output_file)
    print(f"💾 Exported to: {output_file}")
    
    print("\n🎉 All tests passed!")

if __name__ == "__main__":
    test_system()
