# src/api/server.py
from flask import Flask, request, jsonify
from pathlib import Path
import sys

sys.path.append(str(Path(__file__).parent.parent))
from core.engine import DataFactoryEngine
from workers.generator import WorkerPool

app = Flask(__name__)
engine = DataFactoryEngine()
worker_pool = None

@app.route('/start', methods=['POST'])
def start_workers():
    global worker_pool
    if worker_pool is None:
        data = request.json
        num_workers = data.get('workers', 2)
        model = data.get('model', 'TinyLlama/TinyLlama-1.1B-Chat-v1.0')
        
        worker_pool = WorkerPool(num_workers, model)
        worker_pool.start(engine.job_queue, engine)
        
        return jsonify({'status': 'started', 'workers': num_workers})
    return jsonify({'status': 'already_running'})

@app.route('/job', methods=['POST'])
def create_job():
    config = request.json
    job_id = engine.create_job(config)
    return jsonify({'job_id': job_id, 'status': 'queued'})

@app.route('/job/<job_id>', methods=['GET'])
def get_job(job_id):
    status = engine.get_job_status(job_id)
    if status:
        return jsonify(status)
    return jsonify({'error': 'Job not found'}), 404

@app.route('/stats', methods=['GET'])
def get_stats():
    return jsonify({
        'total_jobs': engine.get_total_jobs(),
        'completed_jobs': engine.get_completed_jobs(),
        'active_workers': worker_pool.num_workers if worker_pool else 0
    })

if __name__ == '__main__':
    app.run(host='0.0.0.0', port=5000, debug=True)
