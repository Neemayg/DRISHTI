# DRISHTI ML Integration Guide (CH1)

This guide documents the setup, runtime environment, path resolution, security parameters, and failure modes of the ML model integration.

---

## 1. Local Environment Requirements

- **Python Version**: Python 3.9+
- **Python Package Dependencies**:
  ```bash
  pip install pandas numpy scikit-learn xgboost lightgbm catboost joblib
  ```
- **Rust Workspace**: Rust stable (`cargo check --workspace` & `cargo test --workspace`).

---

## 2. Configuration & Path Resolution

- `DRISHTI_PYTHON_PATH`: Overrides default Python binary location (default: `python3`).
- `DRISHTI_MODEL_DIR`: Overrides model artifact path (default: `ML/data_pipeline/models/` relative to `inference.py`).

---

## 3. Subprocess Security & Safety Guarantees

- **No Shell Execution**: `PythonModelAdapter` uses direct OS process creation via `std::process::Command::new(...)`. Shell interpolation is strictly prohibited, eliminating shell injection vulnerabilities.
- **Controlled Arguments**: Arguments are passed via distinct vector elements (`["--json-input", "<payload>"]`).
- **Clean Fallback & Error Handling**: Failure to invoke Python returns explicit Rust application errors (`InferenceError`). Mock mode (`--mock`) is strictly opt-in for testing and never triggered silently in production.

---

## 4. Verification Commands

```bash
# Unit & Integration Tests
cargo test --workspace

# Real ML Telemetry Analysis (Terminal View)
cargo run --package drishti-cli -- analyze data/samples/sample_telemetry.json

# Real ML Telemetry Analysis (JSON View)
cargo run --package drishti-cli -- analyze data/samples/sample_telemetry.json --json
```
