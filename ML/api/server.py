from flask import Flask, request, jsonify
from flask_cors import CORS
import sys
import os
import uuid
from datetime import datetime, timezone

# Add data_pipeline to path so we can import inference
sys.path.append(os.path.join(os.path.dirname(__file__), '..', 'data_pipeline'))
import inference

app = Flask(__name__)
CORS(app)  # Allow extension to hit this local API

# In-memory store for demo purposes
INCIDENTS = {}

@app.route('/v1/analyze', methods=['POST'])
def analyze():
    """Receives raw network telemetry, runs the model, and returns a ThreatResult."""
    data = request.json
    if not data:
        return jsonify({"error": "No JSON payload provided"}), 400
        
    try:
        # 1. Run real DRISHTI inference
        result = inference.run_inference(data)
        
        # 2. Inject context (Incident ID, Timestamp)
        incident_id = f"INC-{str(uuid.uuid4())[:8].upper()}"
        result['incident_id'] = incident_id
        result['timestamp'] = datetime.now(timezone.utc).isoformat()
        
        # 3. Store incident in memory
        INCIDENTS[incident_id] = result
        
        return jsonify(result), 200
        
    except Exception as e:
        return jsonify({"error": str(e)}), 500

@app.route('/v1/incidents/<incident_id>/decision', methods=['POST'])
def make_decision(incident_id):
    """Receives human decisions from the browser extension."""
    if incident_id not in INCIDENTS:
        return jsonify({"error": "Incident not found"}), 404
        
    decision = request.json.get('decision')
    if decision not in ['investigate', 'approve', 'reject', 'defer']:
        return jsonify({"error": "Invalid decision"}), 400
        
    # Map decision to state
    state_map = {
        'investigate': 'INVESTIGATING',
        'approve': 'APPROVED',
        'reject': 'REJECTED',
        'defer': 'DEFERRED'
    }
    
    INCIDENTS[incident_id]['decision_state'] = state_map[decision]
    
    return jsonify({
        "status": "success",
        "incident_id": incident_id,
        "decision_state": state_map[decision]
    }), 200

if __name__ == '__main__':
    print("Starting DRISHTI Local API on port 5000 (Hot-Reload Enabled)...")
    app.run(host='127.0.0.1', port=5000, debug=True)
