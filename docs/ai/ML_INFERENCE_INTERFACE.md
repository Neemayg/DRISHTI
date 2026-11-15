# DRISHTI Machine-Readable ML Inference Interface

This document specifies the IPC interface used by Rust (`crates/drishti-inference`) to invoke the Python ML inference engine (`ML/data_pipeline/inference.py`).

---

## 1. Subprocess Execution Mechanism

```text
+-----------------------+                         +-------------------------------+
|                       |  --json-input '<JSON>' |                               |
|   drishti-cli / core  | ---------------------> |  ML/data_pipeline/inference.py|
|  (PythonModelAdapter) |                         |      (Python 3 Runtime)       |
|                       | <--------------------- |                               |
+-----------------------+     JSON stdout         +-------------------------------+
```

- **Execution Command**: Direct process execution (no shell wrapper).
- **Executable**: Configurable via `DRISHTI_PYTHON_PATH` environment variable (defaults to `python3`).
- **Arguments**: `["ML/data_pipeline/inference.py", "--json-input", "<telemetry_json_string>"]` or `["ML/data_pipeline/inference.py", "--json-file", "<file_path>"]`.
- **Portability**: Path resolution uses `os.path.dirname(os.path.abspath(__file__))` and `DRISHTI_MODEL_DIR`.

---

## 2. Input Payload Format

Passed via `--json-input` flag:

```json
{
  "protocol": "udp",
  "duration_sec": 150.0,
  "src_bytes": 10500,
  "dst_bytes": 500,
  "src_pkts": 50,
  "dst_pkts": 5
}
```

---

## 3. Output Payload Format (Stdout)

Successful execution returns status code 0 and valid JSON:

```json
{
  "schema_version": "1.0.0",
  "model_id": "drishti-sota-ensemble",
  "model_version": "SOTA-MAX-v4.0",
  "preprocessing_version": "1.0.0",
  "label_mapping_version": "1.0.0",
  "is_malicious": true,
  "threat_classification": "Other",
  "confidence_score": 0.36065383980770593,
  "risk_level": "Medium",
  "explanation": [
    "High bytes_per_packet_src (210.00) strongly influenced the model.",
    "High src_bytes (10500.00) strongly influenced the model."
  ]
}
```

---

## 4. Error Mapping

When an error occurs, Python returns status code 1 with JSON stdout:

| `error_type` | Trigger Condition | Mapped Rust `InferenceError` |
|---|---|---|
| `MODEL_UNAVAILABLE` | Pickle artifacts missing or unreadable | `InferenceError::ModelUnavailable` |
| `INVALID_INPUT` | Malformed input JSON or missing fields | `InferenceError::InvalidInput` |
| `EXECUTION_FAILED` | Unexpected runtime exception | `InferenceError::ExecutionFailed` |
