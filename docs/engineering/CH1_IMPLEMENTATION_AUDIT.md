# CH1 Implementation Audit

## 1. Trained Model Architecture
- **Model Format:** `joblib` pickled artifacts (`.pkl`).
- **Runtime:** Python 3 (requires `pandas`, `numpy`, `xgboost`, `lightgbm`, `catboost`, `scikit-learn`).
- **Input Schema:** Dictionary containing `protocol`, `duration_sec`, `src_bytes`, `dst_bytes`, `src_pkts`, `dst_pkts`.
- **Preprocessing:** Dynamic generation of flow rates (`bytes_per_packet_src`, `bytes_per_sec`, etc.) and one-hot encoding of protocol. Missing features filled with 0.
- **Prediction Output:** Ensemble soft-voting probability matrix.
- **Inference Command:** The `run_inference(input_data)` function inside `ML/data_pipeline/inference.py`.

## 2. API & Extension Architecture
- **FOUND:** The extension's UI is scaffolded with a hardcoded mock in `service_worker.ts`. The ML model inference logic exists locally as a Python script (`inference.py`).
- **MISSING:** A local HTTP API (e.g. Flask/FastAPI) to bridge the extension and the Python model. The extension currently lacks the "Decision" buttons and `SET_DECISION` message flow.
- **CONFLICTING:** The extension's `ThreatResult` mock lacks `incident_id`, `timestamp`, and `decision_state` fields compared to the canonical spec. `risk_level` in the Python script is a string ("High", "Medium", "Low"), but the spec requests `risk_score` (0-100) and `severity`.
- **UNKNOWN:** Where the human decision will persist. For the MVP, we will log it locally or hold it in memory in the API service.
