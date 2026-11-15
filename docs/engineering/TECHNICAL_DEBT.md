# DRISHTI Technical Debt Tracker

This document tracks known technical debt and semantic refinements deferred to preserve checkpoint stability.

---

## Technical Debts Recorded

### `TD-CH2-01`: Structured Evidence Schema Normalization
- **Context**: CH2 evidence parsed model attribution strings into `Evidence` items.
- **Status**: Resolved in CH4 via `crates/drishti-evidence`.

### `TD-CH2-02`: Threshold Policy Wording Standardization
- **Context**: In CH2 output, risk score `37.6` mapped to `Severity::Medium`, but rationale text stated "risk is low".
- **Status**: Resolved in CH3/CH4.

### `TD-CH3-01` to `TD-CH3-05`: Correlation vs Progression & Honest Status
- **Status**: Resolved in CH4 via strict progression sequence validation (`Progression: Unconfirmed` vs `Confirmed`).

---

### `TD-CH4-01`: Baseline Evidence Verification for Grounded Claims
- **Context**: CH4 generated `[KNOWN] Telemetry flow characteristics match benign baseline traffic parameters` without explicit baseline data.
- **Goal**: Omit or label claims as `[UNCERTAIN]` unless verified baseline telemetry data is present.
- **Status**: Scheduled for CH5.

### `TD-CH4-02`: Explicit Evidence Weight Semantics
- **Context**: Model feature importances defaulted to `0.50` when feature importance values were not parsed.
- **Goal**: Distinguish normalized model importance weights from default telemetry weights.
- **Status**: Scheduled for CH5.

### `TD-CH4-03`: Incident Confidence vs Event Confidence Decoupling
- **Context**: CH4 recommendation rationale cited peak single-event confidence rather than unified incident confidence.
- **Goal**: Define `Confidence` separately for individual telemetry events (`event_confidence`) and unified incidents (`incident_confidence`).
- **Status**: Scheduled for CH5.

### `TD-CH4-04`: Consistent ID Provenance across Explanations & Policy
- **Context**: Recommendations cited generic strings instead of specific event/incident IDs.
- **Goal**: Standardize ID references (`INC-001`, `EV-001`, `ACT-POLICY-01`) in recommendations and audit trails.
- **Status**: Scheduled for CH5.
