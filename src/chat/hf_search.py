# src/chat/hf_search.py
from huggingface_hub import HfApi, list_models, model_info
import traceback

class HuggingFaceSearch:
    def __init__(self):
        self.api = HfApi()
        
    def search_models(self, query, limit=20):
        try:
            print(f"Searching for: '{query}'")
            
            models_iterator = list_models(
                search=query if query else None,
                sort="downloads",
                direction=-1,
                limit=limit * 2
            )
            
            results = []
            for model in models_iterator:
                try:
                    info = model_info(model.id)
                    size = self._get_size(info)
                    
                    model_data = {
                        'id': model.id,
                        'name': model.id,
                        'author': model.id.split('/')[0] if '/' in model.id else 'unknown',
                        'downloads': getattr(info, 'downloads', 0),
                        'likes': getattr(info, 'likes', 0),
                        'tags': getattr(info, 'tags', []),
                        'library': 'transformers',
                        'size_estimate': size,
                        'description': self._get_description(model.id, getattr(info, 'tags', []))
                    }
                    results.append(model_data)
                    
                    if len(results) >= limit:
                        break
                        
                except Exception as e:
                    print(f"Skip {model.id}: {e}")
                    continue
            
            print(f"Found {len(results)} models")
            return results
            
        except Exception as e:
            print(f"Error: {e}")
            traceback.print_exc()
            return []
    
    def _get_size(self, info):
        """دریافت حجم واقعی از HuggingFace"""
        try:
            # روش 1: از safetensors
            if hasattr(info, 'safetensors') and info.safetensors:
                total = info.safetensors.get('total', 0)
                if total > 0:
                    return self._bytes_to_readable(total)
            
            # روش 2: از usedStorage (کل فضا)
            if hasattr(info, 'usedStorage') and info.usedStorage:
                return self._bytes_to_readable(info.usedStorage)
            
        except Exception as e:
            print(f"Size calc error: {e}")
        
        # Fallback: تخمین از نام
        return self._estimate_from_name(info.id)
    
    def _bytes_to_readable(self, bytes_size):
        """تبدیل بایت به فرمت خوانا"""
        gb = bytes_size / (1024 ** 3)
        if gb >= 1:
            return f"{gb:.1f} GB"
        
        mb = bytes_size / (1024 ** 2)
        return f"{mb:.0f} MB"
    
    def _estimate_from_name(self, model_id):
        """تخمین از نام"""
        name = model_id.lower()
        sizes = {
            '70b': '130 GB', '65b': '120 GB', '34b': '65 GB', '33b': '62 GB',
            '30b': '60 GB', '13b': '26 GB', '7b': '14 GB', '3b': '6 GB',
            '2.7b': '5.5 GB', '2.5b': '5 GB', '2b': '4 GB', '1.5b': '3 GB',
            '1.3b': '2.6 GB', '1.1b': '2.2 GB', '1b': '2 GB', '0.5b': '1 GB'
        }
        for key, size in sizes.items():
            if key in name:
                return size
        return "Unknown"
    
    def _get_description(self, model_id, tags):
        """توضیحات مدل"""
        if 'conversational' in tags or 'chat' in tags:
            return "Chat Model"
        elif 'code' in tags:
            return "Code Generation"
        elif 'text-generation' in tags:
            return "Text Generation"
        
        name = model_id.lower()
        if 'chat' in name:
            return "Chat Model"
        elif 'code' in name or 'coder' in name:
            return "Code Generation"
        elif 'instruct' in name:
            return "Instruction Following"
        
        return "Language Model"
    
    def get_popular_models(self, limit=10):
        return self.search_models('', limit=limit)
