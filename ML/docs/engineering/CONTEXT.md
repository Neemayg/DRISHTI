# DRISHTI Canonical Engineering Context
> **Single Source of Truth for Handover & Downstream Integration**

## 1. Project Overview
**DRISHTI (Dynamic Risk Intelligence for Security Threat Identification)** is a lightweight, sovereign-capable security intelligence layer. It transforms raw network security telemetry into explainable, actionable threat decisions. 

It is designed as a **layered intelligence system** rather than an "LLM does everything" monolith. 

---

## 2. Architecture & Responsibilities

The DRISHTI system is divided into three distinct layers. Future developers building the CLI, Web UI, and Mobile Apps must respect these boundaries.

### Layer 1: ML / Predictive Intelligence (CURRENT - COMPLETED)
Responsible for raw predictive signals.
- **Engine:** SOTA Soft-Voting Ensemble (`XGBoost`, `LightGBM`, `CatBoost`).
- **Data:** Trained on 8.85 million unified network flows.
- **Metrics:** 99.0% Accuracy, ~97% Recall on Exploitation, ~93% Recall on Botnets. 
- **Features:** Derives flow-rate context on the fly (`bytes_per_sec`, `byte_ratio`) for extreme sensitivity to stealthy attacks.
- **Output:** Structured JSON prediction.

### Layer 2: Deterministic Logic (PLANNED)
Responsible for reproducible policy and threshold control.
- Consumes the ML JSON output.
- Maps risk/severity based on organizational policy.
- Enforces safety conditions and response constraints.

### Layer 3: AI / Reasoning & Presentation (FUTURE)
Responsible for human-friendly interaction and context.
- Translates structured evidence into rich, grounded explanations.
- Surfaces actionable recommendations (e.g., "Isolate Port 22").
- Drives the CLI, Web UI, and external integrations (SIEM/XDR).

---

## 3. Integration Contract (The ML Interface)

Any downstream application (CLI, API Server, UI) **MUST** interact with the ML layer exclusively through `data_pipeline/inference.py`.

### A. Input Schema
The `run_inference(input_data)` function expects a flat dictionary containing 6 core network telemetry features:
```python
{
    "protocol": "tcp",         # String (tcp, udp, icmp, other)
    "duration_sec": 0.05,      # Float
    "src_bytes": 200,          # Integer
    "dst_bytes": 800,          # Integer
    "src_pkts": 2,             # Integer
    "dst_pkts": 4              # Integer
}
```
*Note: The engine dynamically calculates advanced derived features internally. You do not need to provide them.*

### B. Output Schema
The engine enforces a strict **30% malicious threshold**. If the ensemble is >30% confident of an attack, it flags it. The output is a JSON string:
```json
{
  "is_malicious": true,
  "threat_classification": "Exploitation",
  "confidence_score": 0.5546,
  "risk_level": "Medium",
  "explanation": [
    "High bytes_per_packet_src (100.00) strongly influenced the model.",
    "High src_bytes (200.00) strongly influenced the model."
  ],
  "model_version": "SOTA-MAX-v4.0"
}
```

---

## 4. Repository Map

```text
c:\Users\krish\Desktop\Datasets\ML\
│
├── ANTIGRAVITY_HANDOVER_DRISHTI_PROJECT_CONTEXT.md  # Original Product Goals
├── docs/engineering/CONTEXT.md                      # This file
│
├── data_pipeline/
│   ├── unify_datasets.py        # Generates massive PROD parquet dataset
│   ├── add_sota_features.py     # Generates SOTA derived features (bytes_per_sec)
│   ├── train_model.py           # Trains XGB, LGBM, CatBoost w/ Early Stopping
│   ├── inference.py             # Primary Interface API
│   │
│   └── models/                  # Serialized Joblib Artifacts (Do NOT modify)
│       ├── drishti_xgb_sota.pkl
│       ├── drishti_lgb_sota.pkl
│       ├── drishti_cat_sota.pkl
│       ├── feature_names.pkl
│       └── label_encoder.pkl
```

---

## 5. Development Commands & Dependencies

**Dependencies Required:**
`pip install pandas numpy scikit-learn xgboost lightgbm catboost pyarrow joblib`

**Run Inference Test:**
```bash
python c:\Users\krish\Desktop\Datasets\ML\data_pipeline\inference.py
```

**Retrain Model (Requires Dataset 1-5 CSVs):**
```bash
python c:\Users\krish\Desktop\Datasets\ML\data_pipeline\unify_datasets.py
python c:\Users\krish\Desktop\Datasets\ML\data_pipeline\add_sota_features.py
python c:\Users\krish\Desktop\Datasets\ML\data_pipeline\train_model.py
```

---

## 6. Handoff Notes for the Next Developer

- **Do NOT attempt to make `inference.py` return raw probabilities instead of JSON.** The purpose of DRISHTI is to output *decisions*, not raw math. 
- **The model is highly sensitive to Botnets and Exploits.** Because we applied massive class weights, false positives for 'Exploitation' might occasionally happen on weird traffic. This is a deliberate security tradeoff (better safe than breached).
- **Your next immediate step** is to build the CLI wrapper or Flask/FastAPI server (Layer 2 & 3) around `inference.py` so the Web UI can begin querying it. 
