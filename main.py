# main.py
import sys
from pathlib import Path
from config import Config
from src.core.engine import DataFactoryEngine
from src.workers.generator import WorkerPool
import time

def main():
    print("🏭 ArpaData Factory - Windows Native")
    print("=" * 50)
    
    # Initialize
    Config.init_dirs()
    engine = DataFactoryEngine()
    
    # Get user input
    print("\nانتخاب مدل:")
    print("1. TinyLlama (سریع کم حجم)")
    print("2. Phi-2 (متوسط)")
    print("3. Gemma-2B (کیفیت بالا)")
    print("4. DeepSeek-Coder (کد)")
    
    choice = input("\nانتخاب (1-4): ").strip()
    model_map = {'1': 'tiny', '2': 'phi', '3': 'gemma', '4': 'deepseek'}
    model_key = model_map.get(choice, 'tiny')
    model_name = Config.MODELS[model_key]
    
    num_workers = int(input("تعداد Workers (1-4): ") or "2")
    sample_count = int(input("تعداد نمونه: ") or "100")
    data_type = input("نوع داده (code/text/dialogue): ").strip() or "text"
    topic = input("موضوع: ").strip() or "general programming"
    
    print(f"\n✅ شروع تولید با {model_name}")
    print(f"Workers: {num_workers}, Samples: {sample_count}")
    
    # Create job
    job_config = {
        'model': model_name,
        'count': sample_count,
        'type': data_type,
        'topic': topic,
        'prompt_template': f"Generate {data_type} about: "
    }
    
    job_id = engine.create_job(job_config)
    print(f"\n📋 Job ID: {job_id}")
    
    # Start workers
    worker_pool = WorkerPool(num_workers, model_name)
    worker_pool.start(engine.job_queue, engine)
    
    # Monitor progress
    print("\n🔄 در حال تولید...")
    while True:
        status = engine.get_job_status(job_id)
        if status and status['status'] == 'completed':
            print(f"\n✅ تکمیل شد! {status['samples']} نمونه تولید شد")
            break
        time.sleep(2)
        print(".", end="", flush=True)
    
    # Export
    output_file = Config.OUTPUT_DIR / f"{job_id}.json"
    engine.export_job(job_id, output_file)
    print(f"\n💾 ذخیره شد: {output_file}")

if __name__ == "__main__":
    main()
