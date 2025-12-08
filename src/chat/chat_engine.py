# src/chat/chat_engine.py
from transformers import pipeline, AutoTokenizer, AutoModelForCausalLM
import torch
from typing import List, Dict

class ChatEngine:
    def __init__(self):
        self.model = None
        self.tokenizer = None
        self.generator = None
        self.model_name = None
        self.conversation_history = []
        
    def load_model(self, model_name: str):
        print(f"🔄 Loading model: {model_name}")
        
        try:
            self.model_name = model_name
            
            # Check if GPU available
            device = 0 if torch.cuda.is_available() else -1
            dtype = torch.float16 if torch.cuda.is_available() else torch.float32
            
            self.generator = pipeline(
                'text-generation',
                model=model_name,
                device=device,
                torch_dtype=dtype,
                max_length=2048
            )
            
            print(f"✅ Model loaded: {model_name}")
            print(f"🖥️  Device: {'GPU' if device == 0 else 'CPU'}")
            return True
            
        except Exception as e:
            print(f"❌ Error loading model: {e}")
            return False
    
    def chat(self, user_message: str, max_length=512, temperature=0.7) -> str:
        if not self.generator:
            return "❌ Model not loaded. Please load a model first."
        
        # Add to history
        self.conversation_history.append({"role": "user", "content": user_message})
        
        # Build prompt with history
        prompt = self._build_prompt()
        
        try:
            response = self.generator(
                prompt,
                max_length=max_length,
                temperature=temperature,
                do_sample=True,
                num_return_sequences=1,
                pad_token_id=self.generator.tokenizer.eos_token_id
            )
            
            # Extract response
            full_text = response[0]['generated_text']
            
            # Remove prompt from response
            assistant_response = full_text[len(prompt):].strip()
            
            # Add to history
            self.conversation_history.append({"role": "assistant", "content": assistant_response})
            
            return assistant_response
            
        except Exception as e:
            return f"❌ Error: {str(e)}"
    
    def _build_prompt(self) -> str:
        # Simple prompt format
        prompt = ""
        for msg in self.conversation_history:
            if msg["role"] == "user":
                prompt += f"User: {msg['content']}\n"
            else:
                prompt += f"Assistant: {msg['content']}\n"
        
        prompt += "Assistant: "
        return prompt
    
    def clear_history(self):
        self.conversation_history = []
        print("🗑️  Conversation history cleared")
    
    def get_history(self) -> List[Dict]:
        return self.conversation_history
    
    def is_loaded(self) -> bool:
        return self.generator is not None
    
    def get_model_info(self) -> Dict:
        if not self.model_name:
            return {"loaded": False}
        
        return {
            "loaded": True,
            "model_name": self.model_name,
            "device": "GPU" if torch.cuda.is_available() else "CPU",
            "history_length": len(self.conversation_history)
        }
