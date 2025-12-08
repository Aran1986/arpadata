# chat_server.py
from flask import Flask, render_template, request, jsonify, send_file
from src.chat.lm_studio_client import LMStudioClient
from src.chat.hf_search import HuggingFaceSearch
from src.generators.code_factory import code_factory
import asyncio
import threading

app = Flask(__name__)
lm_client = LMStudioClient()
hf_search = HuggingFaceSearch()

# صفحه اصلی → Generator Dashboard
@app.route('/')
def index():
    return render_template('generator.html')

# صفحه چت
@app.route('/chat')
def chat_page():
    return render_template('chat.html')

# HuggingFace search
@app.route('/models/popular', methods=['GET'])
def popular_models():
    try:
        models = hf_search.get_popular_models(limit=15)
        return jsonify(models)
    except Exception as e:
        return jsonify([])

@app.route('/models/search', methods=['GET'])
def search_models():
    try:
        query = request.args.get('q', '')
        models = hf_search.search_models(query, limit=20)
        return jsonify(models)
    except Exception as e:
        return jsonify([])

# LM Studio status
@app.route('/lm_studio/status', methods=['GET'])
def lm_studio_status():
    running = lm_client.is_server_running()
    models = lm_client.get_loaded_models() if running else []
    return jsonify({'running': running, 'models': models})

# Chat endpoint
@app.route('/api/chat', methods=['POST'])
def chat():
    try:
        data = request.json
        user_message = data.get('message')
        response = lm_client.chat(user_message)
        return jsonify({'response': response})
    except Exception as e:
        return jsonify({'response': f'Error: {str(e)}'})

@app.route('/clear', methods=['POST'])
def clear():
    lm_client.clear_history()
    return jsonify({'success': True})

@app.route('/info', methods=['GET'])
def info():
    return jsonify(lm_client.get_model_info())

# Code Generation endpoints
@app.route('/generate', methods=['POST'])
def generate_code():
    try:
        config = request.json
        
        # Validation
        required = ['language', 'codeType', 'topic', 'variations', 'minLines', 'maxLines']
        for field in required:
            if field not in config:
                return jsonify({'success': False, 'error': f'Missing field: {field}'})
        
        # Create job
        job_id = code_factory.create_job(config)
        
        # Start generation in background
        def run_generation():
            loop = asyncio.new_event_loop()
            asyncio.set_event_loop(loop)
            loop.run_until_complete(code_factory.generate_code(job_id))
        
        thread = threading.Thread(target=run_generation)
        thread.daemon = True
        thread.start()
        
        return jsonify({'success': True, 'job_id': job_id})
        
    except Exception as e:
        return jsonify({'success': False, 'error': str(e)})

@app.route('/generate/status/<job_id>', methods=['GET'])
def generation_status(job_id):
    try:
        status = code_factory.get_job_status(job_id)
        return jsonify(status)
    except Exception as e:
        return jsonify({'error': str(e)})

@app.route('/generate/download/<job_id>', methods=['GET'])
def download_results(job_id):
    try:
        zip_buffer = code_factory.create_download_package(job_id)
        
        if zip_buffer:
            return send_file(
                zip_buffer,
                mimetype='application/zip',
                as_attachment=True,
                download_name=f'generated_code_{job_id[:8]}.zip'
            )
        else:
            return jsonify({'error': 'Job not found or not completed'}), 404
            
    except Exception as e:
        return jsonify({'error': str(e)}), 500

if __name__ == '__main__':
    print("=" * 60)
    print("🚀 ArpaData Code Factory")
    print("=" * 60)
    print("📡 Dashboard: http://localhost:5001")
    print("💬 Chat: http://localhost:5001/chat")
    print("🔗 LM Studio: http://localhost:1234")
    print("=" * 60)
    print("✨ Features:")
    print("   - Real code execution & validation")
    print("   - Quality scoring (syntax + runtime)")
    print("   - Token & price calculation")
    print("   - ZIP download with metadata")
    print("=" * 60)
    print("⚠️  Make sure LM Studio is running!")
    print("=" * 60)
    
    app.run(host='0.0.0.0', port=5001, debug=True, threaded=True)
