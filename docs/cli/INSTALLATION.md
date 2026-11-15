# DRISHTI CLI Installation & Deployment Guide

This document details how to build, install, and verify the DRISHTI CLI on macOS and Linux systems.

---

## 1. Prerequisites

### Rust Toolchain
- Rust 1.75+ (Edition 2021)
- Cargo build system

### Python Runtime (for Real ML Inference)
- Python 3.9 - 3.13
- Required Python packages:
  ```bash
  pip install joblib numpy pandas xgboost lightgbm catboost scikit-learn
  ```

---

## 2. Building from Source

To build the optimized release binary from the workspace repository:

```bash
git clone https://github.com/InnoShay/Synapse-Innovators.git
cd Synapse-Innovators
cargo build --release --package drishti-cli
```

The resulting binary will be located at:
`./target/release/drishti`

---

## 3. Local System Installation

To install `drishti` into your Cargo binary directory (`~/.cargo/bin`):

```bash
cargo install --path apps/drishti-cli --force
```

Ensure `~/.cargo/bin` is present in your system `PATH`:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

---

## 4. Verification

After installation, verify local setup using `drishti doctor`:

```bash
drishti doctor
```

Expected output:
```text
✓ CLI runtime            : drishti 0.8.9-ch8.9 (mac)
✓ Configuration          : Resolved (Source: Built-in Defaults)
✓ Python interpreter     : python3 (Python 3.13.6)
✓ ML inference script    : ML/data_pipeline/inference.py
✓ Model artifacts        : SOTA Ensemble artifacts present (ML/data_pipeline/models)
✓ Feature schema         : 10-Feature Telemetry Schema v1.0.0
✓ Real ML inference      : Predict dry-run OK (Model: drishti-sota-ensemble, Mode: Production)
──────────────────────────────────────────────────────────
STATUS: READY
```
