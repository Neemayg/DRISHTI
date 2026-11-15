# DRISHTI CLI Specification

The DRISHTI CLI (`apps/drishti-cli`) is the canonical command-line interface for the DRISHTI Dynamic Risk Intelligence platform. It provides single-command incident correlation, real ML model inference, defensive policy authorization, and machine-readable JSON integration.

---

## 1. Design Principles

- **Canonical Contract Presentation**: Directly renders authoritative domain objects from `drishti-domain` without security truth re-interpretation.
- **Evidence-Grounded Output**: Displays structured observable evidence tied to natural language claims (`[KNOWN]`, `[INFERRED]`, `[UNCERTAIN]`).
- **Deterministic Defensive Policy**: Prohibits aggressive responses (e.g. host isolation) when incident confidence is below safety thresholds (< 65%).
- **Dual Surface**: Supports human-facing pretty terminal tables and machine-facing canonical JSON (`--json`, `--format json`).
- **Self-Diagnosing & Portable**: Built-in environment diagnostic suite (`drishti doctor`) and layered configuration resolution hierarchy (`drishti-config`).

---

## 2. Command Surface Overview

| Command | Status | Description |
| :--- | :--- | :--- |
| `drishti analyze <input_file>` | **IMPLEMENTED** | Analyzes network security telemetry file into correlated Threat Incidents |
| `drishti doctor` | **IMPLEMENTED** | Diagnoses local DRISHTI installation readiness, Python runtime, script path, and model artifacts |
| `drishti --help` / `-h` | **IMPLEMENTED** | Prints command usage and available flags |
| `drishti --version` / `-v` | **IMPLEMENTED** | Prints CLI version information (`0.1.0`) |
| `drishti inspect <id>` | **FUTURE** | Detailed historic decision lookup (Post-hackathon) |
| `drishti explain <id>` | **FUTURE** | Deep model feature attribution graph (Post-hackathon) |

---

## 3. Supported Flags

| Flag | Values | Description |
| :--- | :--- | :--- |
| `--json` | None | Emits canonical raw JSON directly to `stdout` |
| `--format <format>` | `pretty`, `json` | Sets output format (`pretty` table or `json`) |
| `--mock` | None | Forces fixture-only mock inference engine (Testing path) |
| `--help`, `-h` | None | Displays help menu |
| `--version`, `-v` | None | Displays CLI version |

---

## 4. Architectural Dependency Boundary

DRISHTI CLI is a compiled native Rust binary (`target/release/drishti`). It interfaces with the Python SOTA ensemble model via `PythonModelAdapter`:

- **CLI Binary**: Pure Rust (`drishti`). No C/Python linking overhead.
- **ML Runtime**: Python 3 interpreter (`python3` or `DRISHTI_PYTHON_PATH`).
- **Inference Script**: `ML/data_pipeline/inference.py` (Invoked via non-shell argument array).
- **Model Artifacts**: Trained ensemble pickles & scalers stored in `ML/data_pipeline/models`.

---

## 5. Exit Code Semantics

- **`0`**: Successful execution (`analyze` success, `doctor` READY, `--help`, `--version`).
- **`1`**: Usage / argument error (unknown command, missing input file, unknown flag).
- **`2`**: Input / validation error (file not found, unsupported extension, empty file, malformed JSON, schema mismatch).
- **`3`**: ML engine / runtime failure (model unavailable, python adapter initialization failure, dry-run crash).
