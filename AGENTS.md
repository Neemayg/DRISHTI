# AGENTS.md — Multi-Agent Interaction Rules

This repository is maintained concurrently by human developers, IBM Bob, and Google Antigravity.

## Core Rules

1. **Check State Before Editing**:
   - Inspect [`docs/state/HACKATHON_STATE.md`](docs/state/HACKATHON_STATE.md) and [`docs/state/ACTIVE_WORK.md`](docs/state/ACTIVE_WORK.md).
   - Do not modify files claimed by another agent or developer.

2. **Respect Ownership Boundaries**:
   - Refer to [`docs/state/FILE_OWNERSHIP.md`](docs/state/FILE_OWNERSHIP.md).
   - `ML/data_pipeline/` is owned by the ML team member. Do not alter ML training scripts or model pickles.

3. **No Unrequested Scope Expansion**:
   - Work strictly within the active Checkpoint (currently `CH0_FOUNDATION`).
   - Do not prematurely implement Web UIs, DBs, Docker, or APIs.

4. **Verify Work**:
   - Always run workspace checks (`cargo check --workspace`, `cargo test --workspace`) before finishing your turn.
