# DRISHTI CLI Troubleshooting & Diagnostic Guide

This guide assists operators and developers in diagnosing, resolving, and recovering from runtime errors and configuration issues.

---

## 1. Fast Diagnostic Audit: `drishti doctor`

Run `drishti doctor` to instantly check system readiness:

```bash
drishti doctor
```

---

## 2. Common Failure Categories & Resolution

### Exit Code 1 — Usage & Argument Errors
- **Symptom**: `Error: Unknown flag '--bogus-flag' for 'analyze' command.` or `Error: 'analyze' command requires an input telemetry file path.`
- **Cause**: Invalid command line argument or missing required positional file parameter.
- **Resolution**: Verify command syntax with `drishti --help`.

### Exit Code 2 — Data Validation & File Ingestion Errors
- **Symptom**: `Error: File not found: 'missing.json'` or `Error: Unsupported file extension '.txt'` or `Error: Invalid telemetry schema or JSON syntax`
- **Cause**: Input file path does not exist, file is empty, extension is not `.json` / `.jsonl`, or payload lacks required 10-feature schema fields.
- **Resolution**:
  1. Confirm input file path exists and is readable.
  2. Verify input telemetry contains required fields (`protocol`, `duration_sec`, `src_bytes`, `dst_bytes`, `src_pkts`, `dst_pkts`).

### Exit Code 3 — Real ML Inference & Runtime Errors
- **Symptom**: `Error: ML Model Unavailable` or `Error: Real ML Inference Execution Failed`
- **Cause**: Python binary is missing, `ML/data_pipeline/inference.py` is missing, or required Python dependencies (`joblib`, `xgboost`, `lightgbm`, `catboost`) are not installed.
- **Resolution**:
  1. Verify Python 3 installation: `python3 --version`.
  2. Install required ML packages:
     ```bash
     pip install joblib numpy pandas xgboost lightgbm catboost scikit-learn
     ```
  3. Override Python binary path if necessary using environment variable or `drishti.toml`:
     ```bash
     export DRISHTI_PYTHON_PATH="/usr/local/bin/python3"
     ```

---

## 3. Configuration Precedence & Overrides

DRISHTI resolves runtime configuration in the following order:

```
CLI Flags (--json, --format, etc.)
       ↓
Environment Variables (DRISHTI_PYTHON_PATH, DRISHTI_MODEL_DIR, etc.)
       ↓
Project File (drishti.toml)
       ↓
Built-in Defaults (python3, ML/data_pipeline/inference.py, ML/data_pipeline/models)
```

### Optional `drishti.toml` Example
```toml
python_path = "/usr/bin/python3"
script_path = "ML/data_pipeline/inference.py"
model_dir = "ML/data_pipeline/models"
output_format = "pretty"
```
