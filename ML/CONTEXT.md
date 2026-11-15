# DRISHTI Machine Learning (ML) Subsystem
> **Integration Guide for Mobile App, CLI, and Extension Teams**

This folder contains the core intelligence engine for DRISHTI. The ML layer is completely decoupled from the UI/CLI layers. It acts as a standalone service that takes raw telemetry and returns structured JSON threat decisions.

---

## 1. How to Interface with the ML Engine

As a developer building the App, CLI, or Extension, you do **NOT** need to understand XGBoost, CatBoost, or machine learning math. 

You only need to interact with a single file: `data_pipeline/inference.py`.

### The Contract
Your application must pass a Python dictionary (or JSON payload) to the `run_inference()` function. The engine will dynamically compute flow-rates, run it through the SOTA ensemble, evaluate the 30% security threshold, and return a JSON string.

---

## 2. Input Data Schema (What you send us)

Your layer is responsible for gathering these 6 raw network statistics and passing them to the engine.

```json
{
    "protocol": "tcp",         // String (tcp, udp, icmp, other)
    "duration_sec": 0.05,      // Float: Total flow duration in seconds
    "src_bytes": 200,          // Integer: Bytes sent by source
    "dst_bytes": 800,          // Integer: Bytes received by destination
    "src_pkts": 2,             // Integer: Packets sent by source
    "dst_pkts": 4              // Integer: Packets received by destination
}
```
*(Note: Do not calculate bytes_per_sec or packet ratios. The ML engine calculates advanced derived features dynamically on the fly.)*

---

## 3. Output Data Schema (What we give you back)

The engine will return a strictly formatted JSON string. You should parse this JSON and display it in the App, Extension, or CLI.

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

### Understanding the Output:
- `is_malicious`: Boolean. Use this to trigger a red alert in the UI or block a connection in the Extension.
- `threat_classification`: String. Will be one of: `Normal`, `Exploitation`, `Botnet/Backdoor`, `Reconnaissance`, `DoS/DDoS`, or `Other`.
- `risk_level`: String (`Low`, `Medium`, `High`). Use this for color-coding the UI.
- `explanation`: Array of Strings. Display these bullet points in your App/CLI to explain *why* the traffic was blocked to the user.

---

## 4. How to Test It Locally

If you want to test the ML engine while building your UI, simply run the inference script from this directory:

```bash
cd ML/data_pipeline
python inference.py
```
This will run a dummy Malicious payload and a dummy Benign payload and print the JSON to your terminal so you can verify it works on your machine.

**Requirements:**
Make sure you run `pip install pandas numpy scikit-learn xgboost lightgbm catboost joblib` in your environment before testing.
