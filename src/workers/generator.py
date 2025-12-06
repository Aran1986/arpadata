# src/workers/generator.py
import threading
import queue
from transformers import pipeline
import torch

class DataGenerator:
    def __init__(self, model_name, device=0):
        self.model_name = model_name
        self.device = device
        self.generator = None
        self.is_loaded = False
        
    def load_model(self):
        if not self.is_loaded:
            try:
                self.generator = pipeline(
                    'text-generation',
                    model=self.model_name,
                    device=self.device if torch.cuda.is_available() else -1,
                    torch_dtype=torch.float16 if torch.cuda.is_available() else torch.float32
                )
                self.is_loaded = True
                print(f"✅ Model {self.model_name} loaded")
            except Exception as e:
                print(f"❌ Error loading model: {e}")
    
    def generate_sample(self, prompt, max_length=512):
        if not self.is_loaded:
            self.load_model()
        
        try:
            result = self.generator(
                prompt,
                max_length=max_length,
                num_return_sequences=1,
                temperature=0.7,
                do_sample=True
            )
            return result[0]['generated_text']
        except Exception as e:
            print(f"Error in generation: {e}")
            return f"Error: {str(e)}"
    
    def generate_batch(self, prompts, max_length=512):
        results = []
        for i, prompt in enumerate(prompts):
            print(f"  Generating {i+1}/{len(prompts)}...", end="\r")
            sample = self.generate_sample(prompt, max_length)
            results.append(sample)
        print()
        return results

class WorkerPool:
    def __init__(self, num_workers=2, model_name="TinyLlama/TinyLlama-1.1B-Chat-v1.0"):
        self.num_workers = num_workers
        self.model_name = model_name
        self.workers = []
        self.active = False
        
    def start(self, job_queue, engine):
        self.active = True
        gpu_count = torch.cuda.device_count() if torch.cuda.is_available() else 0
        
        for i in range(self.num_workers):
            device = i % gpu_count if gpu_count > 0 else -1
            worker_thread = threading.Thread(
                target=self._worker_loop,
                args=(i, job_queue, engine, device)
            )
            worker_thread.daemon = True
            worker_thread.start()
            self.workers.append(worker_thread)
            print(f"🔧 Worker {i} started (device: {device})")
    
    def _worker_loop(self, worker_id, job_queue, engine, device):
        generator = DataGenerator(self.model_name, device=device)
        
        while self.active:
            try:
                job_id, config = job_queue.get(timeout=1)
                print(f"\n🔄 Worker {worker_id} processing {job_id}")
                
                prompts = self._build_prompts(config)
                samples = generator.generate_batch(prompts)
                
                engine.save_samples(job_id, samples)
                engine.update_job_status(job_id, "completed")
                
                print(f"✅ Worker {worker_id} completed {job_id}")
                
            except queue.Empty:
                continue
            except Exception as e:
                print(f"❌ Worker {worker_id} error: {e}")
    
    def _build_prompts(self, config):
        template = config.get('prompt_template', 'Generate text about: ')
        count = config.get('count', 10)
        topic = config.get('topic', 'general')
        return [f"{template}{topic}" for _ in range(count)]
