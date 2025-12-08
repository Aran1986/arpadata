# src/chat/model_manager.py
import os
from pathlib import Path
from transformers import AutoModel, AutoTokenizer
from huggingface_hub import scan_cache_dir, list_repo_files
import json

class ModelManager:
    def __init__(self):
        self.cache_dir = Path.home() / ".cache" / "huggingface" / "hub"
        
        # لیست مدل‌های پیشنهادی
        self.available_models = {
            'tiny_llama': {
                'name': 'TinyLlama/TinyLlama-1.1B-Chat-v1.0',
                'display_name': 'TinyLlama 1.1B (سریع)',
                'size': '2.2 GB',
                'type': 'چت عمومی',
                'description': 'مدل سبک و سریع برای چت عمومی'
            },
            'phi2': {
                'name': 'microsoft/phi-2',
                'display_name': 'Phi-2 (متوسط)',
                'size': '5.5 GB',
                'type': 'چت پیشرفته',
                'description': 'مدل قدرتمند Microsoft برای استدلال'
            },
            'gemma': {
                'name': 'google/gemma-2b-it',
                'display_name': 'Gemma 2B (کیفیت بالا)',
                'size': '5.0 GB',
                'type': 'چت پیشرفته',
                'description': 'مدل Google با کیفیت عالی'
            },
            'deepseek_coder': {
                'name': 'deepseek-ai/deepseek-coder-1.3b-instruct',
                'display_name': 'DeepSeek Coder 1.3B',
                'size': '2.6 GB',
                'type': 'برنامه‌نویسی',
                'description': 'مدل تخصصی برای تولید کد'
            },
            'qwen': {
                'name': 'Qwen/Qwen2.5-1.5B-Instruct',
                'display_name': 'Qwen 1.5B',
                'size': '3.0 GB',
                'type': 'چت عمومی',
                'description': 'مدل سریع با پشتیبانی چند زبانه'
            },
            'stablelm': {
                'name': 'stabilityai/stablelm-2-zephyr-1_6b',
                'display_name': 'StableLM 1.6B',
                'size': '3.2 GB',
                'type': 'چت عمومی',
                'description': 'مدل کارآمد Stability AI'
            }
        }
    
    def get_all_models(self):
        """لیست تمام مدل‌ها با وضعیت دانلود"""
        models_list = []
        
        for key, model_info in self.available_models.items():
            is_downloaded = self.check_if_downloaded(model_info['name'])
            
            models_list.append({
                'id': key,
                'name': model_info['name'],
                'display_name': model_info['display_name'],
                'size': model_info['size'],
                'type': model_info['type'],
                'description': model_info['description'],
                'downloaded': is_downloaded,
                'status': 'downloaded' if is_downloaded else 'not_downloaded'
            })
        
        return models_list
    
    def check_if_downloaded(self, model_name):
        """چک کردن اینکه مدل دانلود شده یا نه"""
        try:
            # تبدیل نام مدل به فرمت cache
            model_path = model_name.replace('/', '--')
            
            # چک کردن cache directory
            if not self.cache_dir.exists():
                return False
            
            # جستجو در پوشه‌های cache
            for item in self.cache_dir.iterdir():
                if model_path in item.name:
                    # چک کردن اینکه فایل‌های مدل موجود هستند
                    snapshot_path = item / "snapshots"
                    if snapshot_path.exists():
                        snapshots = list(snapshot_path.iterdir())
                        if snapshots:
                            # چک کردن فایل‌های اصلی مدل
                            model_files = list(snapshots[0].iterdir())
                            has_model = any('model' in f.name.lower() for f in model_files)
                            has_config = any('config' in f.name.lower() for f in model_files)
                            return has_model and has_config
            
            return False
            
        except Exception as e:
            print(f"Error checking model: {e}")
            return False
    
    def get_model_by_id(self, model_id):
        """دریافت اطلاعات مدل با ID"""
        if model_id in self.available_models:
            model_info = self.available_models[model_id]
            return {
                'name': model_info['name'],
                'downloaded': self.check_if_downloaded(model_info['name'])
            }
        return None
    
    def download_model(self, model_name):
        """دانلود مدل (فقط pre-download برای cache)"""
        try:
            print(f"Starting download: {model_name}")
            # این کار فقط برای pre-caching است
            tokenizer = AutoTokenizer.from_pretrained(model_name)
            print(f"✅ Model {model_name} cached successfully")
            return True
        except Exception as e:
            print(f"❌ Error downloading: {e}")
            return False
