# DRISHTI ML Model Contract & Interface Specification (CH1 Finalized)

> **STATUS: FINALIZED FOR CH1 REAL ML INTEGRATION**
>
> *This document defines the formal interface contract between the independent ML engineering pipeline (`ML/data_pipeline/`) and the Rust backend application (`crates/drishti-inference`). Every field status is verified against `ML/data_pipeline/inference.py`.*

---

## 1. Verified Model Version Metadata

| Metadata Field | Value / Implementation | Status |
|---|---|---|
| `model_id` | `drishti-sota-ensemble` | VERIFIED |
| `model_version` | `SOTA-MAX-v4.0` | VERIFIED |
| `schema_version` | `1.0.0` | VERIFIED |
| `preprocessing_version` | `1.0.0` | VERIFIED |
| `label_mapping_version` | `1.0.0` | VERIFIED |
| `framework` | Soft-Voting Ensemble (`XGBoost 3.4.1`, `LightGBM 4.7.0`, `CatBoost 1.2.10`, `scikit-learn 1.7.2`) | VERIFIED |
| `serialization_format` | Joblib serialized artifacts (`.pkl`) | VERIFIED |
| `model_artifact_location` | `ML/data_pipeline/models/` (`drishti_xgb_sota.pkl`, `drishti_lgb_sota.pkl`, `drishti_cat_sota.pkl`) | VERIFIED |
| `required_runtime` | Python 3 (with `pandas`, `numpy`, `scikit-learn`, `xgboost`, `lightgbm`, `catboost`, `joblib`) | VERIFIED |

---

## 2. Preprocessing & Feature Schema Contract

### 2.1 Raw Telemetry Input Schema (From Downstream App)
```json
{
  "protocol": "udp",        // String ("tcp", "udp", "icmp") [VERIFIED]
  "duration_sec": 150.0,    // Float [VERIFIED]
  "src_bytes": 10500,       // Integer [VERIFIED]
  "dst_bytes": 500,         // Integer [VERIFIED]
  "src_pkts": 50,           // Integer [VERIFIED]
  "dst_pkts": 5             // Integer [VERIFIED]
}
```

### 2.2 Dynamically Derived Features (Calculated internally by Python Engine)
```python
bytes_per_packet_src = src_bytes / (src_pkts + 1e-6)
bytes_per_packet_dst = dst_bytes / (dst_pkts + 1e-6)
bytes_per_sec         = (src_bytes + dst_bytes) / (duration_sec + 1e-6)
pkts_per_sec          = (src_pkts + dst_pkts) / (duration_sec + 1e-6)
byte_ratio            = src_bytes / (dst_bytes + 1e-6)
```
- **Categorical Handling**: `protocol` is one-hot encoded (`pd.get_dummies`).
- **Feature Names & Order**: Loaded from `ML/data_pipeline/models/feature_names.pkl` [VERIFIED]. Missing features default to `0`.

---

## 3. Inference Thresholding & Output Semantics

- **Malicious Decision Rule**: Soft-voting average probability across 3 models: `(P_xgb + P_lgb + P_cat) / 3.0`. Malicious probability sum = `1.0 - P(Normal)`. If `P(Malicious) > 0.30`, output `is_malicious = true` [VERIFIED].
- **Class Labels**: Loaded from `label_encoder.pkl` (e.g. `Normal`, `Exploitation`, `Botnet`, `DoS`, `Probe`, `Other`) [VERIFIED].
- **Confidence Semantics**: Probability of top malicious class if malicious, or `P(Normal)` if benign (`[0.0 - 1.0]`) [VERIFIED].
- **Risk Level**: `High` if (`is_malicious` and `confidence > 0.7`), else `Medium` if `is_malicious`, else `Low` [VERIFIED].
- **Explainability**: Top 5 feature attribution factors calculated from averaged XGBoost + LightGBM feature importances [VERIFIED].

---

## 4. Machine-Readable JSON Output Schema

```json
{
  "schema_version": "1.0.0",
  "model_id": "drishti-sota-ensemble",
  "model_version": "SOTA-MAX-v4.0",
  "preprocessing_version": "1.0.0",
  "label_mapping_version": "1.0.0",
  "is_malicious": true,
  "threat_classification": "Other",
  "confidence_score": 0.36065,
  "risk_level": "Medium",
  "explanation": [
    "High bytes_per_packet_src (210.00) strongly influenced the model.",
    "High src_bytes (10500.00) strongly influenced the model."
  ]
}
```

---

## 5. Machine-Readable Error Schema

In case of failure, Python outputs structured JSON to stdout and exits with status 1:

```json
{
  "error": "Failed to load SOTA model artifacts: ...",
  "error_type": "MODEL_UNAVAILABLE" // "INVALID_INPUT" | "EXECUTION_FAILED" | "MODEL_UNAVAILABLE"
}
```
