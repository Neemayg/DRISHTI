# Codebase Audit

## 1. Current Repository
- **Git Status**: Working tree clean, main branch up to date with `origin/main`.
- **Git Branch**: `main` (commit `1ff183a31cb61d13cf0c809dfd02f40708b64248`).
- **Commit History**:
  - `1ff183a`: feat: Add DRISHTI Machine Learning Pipeline and SOTA models (Antigravity)
  - `3b19563`: Initialize DRISHTI architecture and directory structure (InnoShay)
  - `1a75214`: Refactoring the overall approach and restructuring core architecture (InnoShay)
  - `cad1086`: Generated code by Bob (BOB Code Generator)
- **Top-Level Structure**:
  - [`APP/`](file:///Users/neemaysmac/Desktop/Drishti/APP) (skeleton directory, main application client)
  - [`CLI/`](file:///Users/neemaysmac/Desktop/Drishti/CLI) (skeleton directory, CLI application client)
  - [`UI/`](file:///Users/neemaysmac/Desktop/Drishti/UI) (skeleton directory, web UI client)
  - [`EXTENSION/`](file:///Users/neemaysmac/Desktop/Drishti/EXTENSION) (skeleton directory, browser extension client)
  - [`ML/`](file:///Users/neemaysmac/Desktop/Drishti/ML) (Python SOTA ML pipeline & serialized models)
  - [`docs/`](file:///Users/neemaysmac/Desktop/Drishti/docs) (shared architecture, context, API contracts)
  - [`README.md`](file:///Users/neemaysmac/Desktop/Drishti/README.md)
  - [`AGENTS.md`](file:///Users/neemaysmac/Desktop/Drishti/AGENTS.md)

## 2. Existing Applications
- Currently, top-level directories [`APP/`](file:///Users/neemaysmac/Desktop/Drishti/APP), [`CLI/`](file:///Users/neemaysmac/Desktop/Drishti/CLI), [`UI/`](file:///Users/neemaysmac/Desktop/Drishti/UI), and [`EXTENSION/`](file:///Users/neemaysmac/Desktop/Drishti/EXTENSION) contain empty `src/`, `tests/`, and `docs/` subdirectories with basic skeleton `README.md` files.
- No application binary or runnable frontend/backend script exists in `APP/`, `CLI/`, `UI/`, or `EXTENSION/`.

## 3. Existing Backend
- No dedicated web application server (e.g. Node.js Express, Python FastAPI, or Rust Axum) is implemented in the repository yet.
- Backend logic is currently represented solely by the Python ML inference script in [`ML/data_pipeline/inference.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/inference.py).

## 4. Existing Frontend
- No web framework (React, Vue, Svelte, Next.js) or HTML/CSS files exist in [`UI/`](file:///Users/neemaysmac/Desktop/Drishti/UI).
- Frontend client code is pending implementation.

## 5. Existing AI/ML
- **Framework**: Python 3, scikit-learn, XGBoost, LightGBM, CatBoost, pandas, numpy, joblib.
- **Pipeline Files**:
  - [`ML/data_pipeline/inference.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/inference.py): Primary inference engine script with ultra-sensitive SOTA soft-voting ensemble (>30% attack threshold).
  - [`ML/data_pipeline/train_model.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/train_model.py): Model training script.
  - [`ML/data_pipeline/add_sota_features.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/add_sota_features.py): Feature derivation script (`bytes_per_sec`, `byte_ratio`, `bytes_per_packet_src`, etc.).
  - [`ML/data_pipeline/unify_datasets.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/unify_datasets.py): Telemetry dataset unifier.
- **Pre-trained Serialized Models** (`ML/data_pipeline/models/`):
  - [`drishti_xgb_sota.pkl`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/models/drishti_xgb_sota.pkl)
  - [`drishti_lgb_sota.pkl`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/models/drishti_lgb_sota.pkl)
  - [`drishti_cat_sota.pkl`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/models/drishti_cat_sota.pkl)
  - [`feature_names.pkl`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/models/feature_names.pkl)
  - [`label_encoder.pkl`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/models/label_encoder.pkl)
- **Documentation**:
  - [`ML/ANTIGRAVITY_HANDOVER_DRISHTI_PROJECT_CONTEXT.md`](file:///Users/neemaysmac/Desktop/Drishti/ML/ANTIGRAVITY_HANDOVER_DRISHTI_PROJECT_CONTEXT.md)
  - [`ML/docs/engineering/CONTEXT.md`](file:///Users/neemaysmac/Desktop/Drishti/ML/docs/engineering/CONTEXT.md)

## 6. Existing Data / Storage
- Datasets are stored out-of-tree during training.
- Preprocessed model artifacts and serialized encodings are stored in [`ML/data_pipeline/models/`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/models).
- No database engine (SQLite, PostgreSQL, Redis) is currently configured.

## 7. Configuration
- No `.env` or system configuration files are committed.
- Configuration parameters are embedded inside Python scripts (e.g. `base_path` and `model_dir` in [`ML/data_pipeline/inference.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/inference.py)).

## 8. Testing
- No unit tests or automated test suites exist in [`CLI/tests`](file:///Users/neemaysmac/Desktop/Drishti/CLI/tests), [`APP/tests`](file:///Users/neemaysmac/Desktop/Drishti/APP/tests), or [`UI/tests`](file:///Users/neemaysmac/Desktop/Drishti/UI/tests).
- Inline testing block present in `if __name__ == "__main__":` block of [`ML/data_pipeline/inference.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/inference.py).

## 9. Build and Run
- No build configuration (e.g., `Cargo.toml`, `package.json`, `Makefile`, `CMakeLists.txt`) exists at the root or within subdirectories.
- Python ML script can be run directly via `python ML/data_pipeline/inference.py` (assuming Python dependencies are installed).

## 10. Dependencies
- **Python Dependencies**: `pandas`, `numpy`, `scikit-learn`, `xgboost`, `lightgbm`, `catboost`, `joblib`, `pyarrow`.
- **Rust Dependencies**: None declared yet (Rust workspace to be initialized in CH0).

## 11. Security Findings
- **Hardcoded Absolute Path**: Line 10 in [`ML/data_pipeline/inference.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/inference.py) contains a hardcoded Windows path: `base_path = r"c:\Users\krish\Desktop\Datasets\ML"`. This causes immediate failure when executed on non-Windows environments (such as macOS/Linux) or when run from a different clone location.
- **Committed Binary Model Artifacts**: Model `.pkl` files are committed to Git. While expected for model distribution, care must be taken regarding size limit and verification.
- **No API Secrets Exposed**: Code inspection confirms zero API keys, tokens, or credentials are hardcoded or committed.

## 12. Generated-Code Assessment
- The repository structure generated by IBM Bob created 4 top-level client directories ([`APP/`](file:///Users/neemaysmac/Desktop/Drishti/APP), [`CLI/`](file:///Users/neemaysmac/Desktop/Drishti/CLI), [`UI/`](file:///Users/neemaysmac/Desktop/Drishti/UI), [`EXTENSION/`](file:///Users/neemaysmac/Desktop/Drishti/EXTENSION)) and initial empty documentation files ([`docs/ARCHITECTURE.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/ARCHITECTURE.md), [`docs/CONTEXT.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/CONTEXT.md), [`docs/API_CONTRACT.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/API_CONTRACT.md), [`docs/TEAM_WORKFLOW.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/TEAM_WORKFLOW.md)).
- **Useful**: The top-level taxonomy cleanly maps to the product delivery surfaces.
- **Incomplete**: All 4 client directories contain empty placeholders without code or build manifests. `AGENTS.md` and `docs/*.md` are 0-byte empty files.
- **Action**: Retain top-level directory names to preserve compatibility, but bootstrap the actual Rust CLI workspace in the primary development surface (`apps/drishti-cli` and `crates/`).

## 13. Keep
- [`ML/data_pipeline/`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline): Keep intact as the canonical ML engine developed independently by the ML team member.
- [`ML/docs/engineering/CONTEXT.md`](file:///Users/neemaysmac/Desktop/Drishti/ML/docs/engineering/CONTEXT.md) & [`ML/ANTIGRAVITY_HANDOVER_DRISHTI_PROJECT_CONTEXT.md`](file:///Users/neemaysmac/Desktop/Drishti/ML/ANTIGRAVITY_HANDOVER_DRISHTI_PROJECT_CONTEXT.md): Keep as authoritative reference.
- Top-level directory layout (`APP`, `CLI`, `UI`, `EXTENSION`, `ML`, `docs`).

## 14. Replace
- Empty root [`AGENTS.md`](file:///Users/neemaysmac/Desktop/Drishti/AGENTS.md): Replace with active agent collaboration guidelines, state tracking rules, and file ownership boundaries.
- Empty top-level documentation files in `docs/`: Replace/populate with structured architecture and engineering specifications.

## 15. Remove Later
- Legacy empty placeholder files inside [`CLI/src`](file:///Users/neemaysmac/Desktop/Drishti/CLI/src), [`APP/src`](file:///Users/neemaysmac/Desktop/Drishti/APP/src), etc., when clients are fully wired to the Rust workspace.
- No files are to be deleted in CH0.

## 16. Blockers
- **Hardcoded Path in ML Inference**: [`ML/data_pipeline/inference.py`](file:///Users/neemaysmac/Desktop/Drishti/ML/data_pipeline/inference.py) relies on `c:\Users\krish\...`. Path resolution needs to be made relative to script location (`os.path.dirname(os.path.abspath(__file__))`) when invoking inference.

## 17. Recommended Next Steps
1. Bootstrap Cargo workspace at root (`Cargo.toml`, `rust-toolchain.toml`).
2. Create Rust packages: `apps/drishti-cli`, `crates/drishti-domain`, `crates/drishti-inference`, `crates/drishti-ingest`, `crates/drishti-core`, `crates/drishti-output`.
3. Publish architecture specs: `DEPENDENCY_RULES.md`, `DOMAIN_MODEL.md`, `CLI_SPEC.md`, `ML_MODEL_CONTRACT.md`, `GOLDEN_PATH.md`.
4. Establish repository state tracking in `docs/state/`.
5. Run workspace verification (`cargo check`, `cargo test`, `drishti --help`, `drishti analyze <fixture>`).
