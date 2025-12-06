# config.py
from pathlib import Path

class Config:
    # Paths
    BASE_DIR = Path(__file__).parent
    DATA_DIR = BASE_DIR / "data"
    MODELS_DIR = BASE_DIR / "models"
    OUTPUT_DIR = BASE_DIR / "output"
    
    # Models
    MODELS = {
        'tiny': 'TinyLlama/TinyLlama-1.1B-Chat-v1.0',
        'phi': 'microsoft/phi-2',
        'gemma': 'google/gemma-2b-it',
        'deepseek': 'deepseek-ai/deepseek-coder-1.3b-instruct'
    }
    
    # Worker Settings
    DEFAULT_WORKERS = 2
    BATCH_SIZE = 10
    MAX_LENGTH = 512
    
    # Quality
    QUALITY_THRESHOLD = 0.80
    
    # Pricing (per 1K samples)
    PRICING = {
        'code': 3.0,
        'text': 1.5,
        'dialogue': 2.5,
        'medical': 20.0,
        'legal': 30.0,
        'financial': 25.0
    }
    
    @classmethod
    def init_dirs(cls):
        cls.DATA_DIR.mkdir(exist_ok=True)
        cls.MODELS_DIR.mkdir(exist_ok=True)
        cls.OUTPUT_DIR.mkdir(exist_ok=True)
