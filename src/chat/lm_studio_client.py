# src/chat/lm_studio_client.py
import requests
import json

class LMStudioClient:
    def __init__(self, base_url="http://localhost:1234"):
        self.base_url = base_url
        self.conversation_history = []
        
    def is_server_running(self):
        try:
            response = requests.get(f"{self.base_url}/v1/models", timeout=2)
            return response.status_code == 200
        except:
            return False
    
    def get_loaded_models(self):
        try:
            response = requests.get(f"{self.base_url}/v1/models")
            if response.status_code == 200:
                data = response.json()
                return data.get('data', [])
        except:
            pass
        return []
    
    def chat(self, user_message: str, max_tokens=500, temperature=0.7):
        if not self.is_server_running():
            return "❌ LM Studio is not running. Please start LM Studio and load a model."
        
        self.conversation_history.append({
            "role": "user",
            "content": user_message
        })
        
        try:
            response = requests.post(
                f"{self.base_url}/v1/chat/completions",
                json={
                    "messages": self.conversation_history,
                    "max_tokens": max_tokens,
                    "temperature": temperature
                },
                timeout=60
            )
            
            if response.status_code == 200:
                data = response.json()
                assistant_message = data['choices'][0]['message']['content']
                
                self.conversation_history.append({
                    "role": "assistant",
                    "content": assistant_message
                })
                
                return assistant_message
            else:
                return f"❌ Error: {response.status_code}"
                
        except Exception as e:
            return f"❌ Error: {str(e)}"
    
    def clear_history(self):
        self.conversation_history = []
    
    def get_model_info(self):
        models = self.get_loaded_models()
        if models:
            return {
                "loaded": True,
                "model_name": models[0].get('id', 'Unknown'),
                "server": "LM Studio"
            }
        return {"loaded": False}
