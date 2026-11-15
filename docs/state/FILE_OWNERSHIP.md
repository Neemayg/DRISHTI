# DRISHTI File Ownership Boundaries

To prevent conflicting edits across developers and AI agents, component ownership is partitioned as follows:

| Directory / File Area | Primary Owner | Restrictions |
|---|---|---|
| `apps/drishti-cli/` | Antigravity / Rust Team | Standard Rust CLI application surface |
| `crates/` | Antigravity / Rust Team | Core Rust domain, core, ingest, inference, output crates |
| `ML/data_pipeline/` | ML Team Member | **DO NOT MODIFY**. ML team owns training & model artifacts. |
| `docs/architecture/` | Lead Architect / Shared | Architecture rules, domain models, dependency rules |
| `docs/engineering/` | Lead Architect / Shared | Codebase audit, golden path, engineering standards |
| `docs/state/` | Shared State Manager | State tracking, task board, active work |
| `UI/`, `APP/`, `EXTENSION/` | Future Client Teams | Deferred until CH0/CH1 complete |
