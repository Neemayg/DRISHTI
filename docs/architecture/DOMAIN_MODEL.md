# DRISHTI Domain Model Contract

This document defines the core domain concepts for DRISHTI. The domain layer (`drishti-domain`) provides the unified, type-safe representation consumed by CLI, Web UI, Mobile Apps, and integration endpoints.

> [!IMPORTANT]
> Detailed canonical contracts for cross-platform delivery are documented in:
> - [`DOMAIN_CONTRACT.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/architecture/DOMAIN_CONTRACT.md) — Unified Domain Object Model
> - [`DECISION_CONTRACT.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/architecture/DECISION_CONTRACT.md) — Decision & Confidence Decoupling Contract
> - [`POLICY_CONTRACT.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/architecture/POLICY_CONTRACT.md) — Deterministic Defensive Policy Contract
> - [`CLIENT_CONSUMPTION_CONTRACT.md`](file:///Users/neemaysmac/Desktop/Drishti/docs/architecture/CLIENT_CONSUMPTION_CONTRACT.md) — Multi-Client Consumption Rules & Semantics

## 1. Domain Entities & Concepts

### 1.1 `ThreatResult` (Primary Canonical Model)
- **Purpose**: The top-level canonical container representing a complete security decision for an analyzed telemetry item.
- **Required Information**:
  - `id`: Unique identifier (UUIDv4)
  - `timestamp`: ISO-8601 string
  - `telemetry_summary`: Source/destination IP, port, protocol
  - `classification`: `ThreatClassification`
  - `severity`: `Severity`
  - `confidence`: `Confidence`
  - `risk_score`: `RiskScore`
  - `evidence`: List of `Evidence` items
  - `context`: `ThreatContext`
  - `recommendation`: `Recommendation`
  - `human_decision`: Optional `HumanDecision`
- **Consumers**: CLI renderer, Web UI state, API JSON responses, SIEM export.
- **Derivation**: Derived by `drishti-core` aggregating ML inference outputs with deterministic risk logic.

---

### 1.2 `ThreatClassification`
- **Purpose**: Categorizes the nature of the detected activity.
- **Required Information**: `category` (e.g. `Normal`, `Exploitation`, `Botnet`, `DoS`, `Probe`), `family_name` (optional sub-type).
- **Consumers**: `ThreatResult`, UI badge displays, CLI summary tables.
- **Derivation**: **Model-derived** (from ML ensemble probabilities).

---

### 1.3 `Severity`
- **Purpose**: Expresses the impact potential of the classified threat.
- **Required Information**: Enum (`Low`, `Medium`, `High`, `Critical`).
- **Consumers**: Priority queue, alerting, dashboard color coding.
- **Derivation**: **System-derived** (deterministic mapping based on threat type, confidence, and organizational threshold policy).

---

### 1.4 `Confidence`
- **Purpose**: Measures the statistical certainty of the prediction.
- **Required Information**: Float value normalized between `0.0` and `1.0`.
- **Consumers**: Threat analysts, automated threshold filters.
- **Derivation**: **Model-derived** (ensemble prediction probability).

---

### 1.5 `RiskScore`
- **Purpose**: Provides a normalized numerical risk index.
- **Required Information**: Numerical score `0.0 - 100.0`, `risk_level` (`Low`, `Medium`, `High`, `Critical`).
- **Consumers**: Risk trends, executive reporting, sorting/filtering.
- **Derivation**: **System-derived** (combines Model Confidence with Threat Severity and Context).

---

### 1.6 `Evidence`
- **Purpose**: Explains why the decision was made, grounding predictions in telemetry features.
- **Required Information**: `feature_name`, `observed_value`, `importance_weight`, `explanation_text`.
- **Consumers**: Security analysts, explainability views, audit logs.
- **Derivation**: **Model-derived & System-derived** (derived feature attribution combined with explainability engine).

---

### 1.7 `ThreatContext`
- **Purpose**: Supplies environment and telemetry context surrounding the observation.
- **Required Information**: `protocol`, `src_ip`, `dst_ip`, `src_port`, `dst_port`, `duration_sec`, `bytes_transferred`, `packets_transferred`.
- **Consumers**: Incident investigation views, flow correlation.
- **Derivation**: **System-derived** (parsed directly from raw network telemetry).

---

### 1.8 `Recommendation`
- **Purpose**: Recommends appropriate defensive response actions to the human operator.
- **Required Information**: `action_id`, `summary`, `action_type` (e.g., `BlockPort`, `IsolateHost`, `InspectPayload`, `Monitor`), `rationale`, `is_automated_eligible`.
- **Consumers**: Operator dashboard, response execution modal, CLI action prompts.
- **Derivation**: **System-derived / Reasoning Layer** (policy matrix driven by threat classification and severity).

---

### 1.9 `HumanDecision`
- **Purpose**: Records human operator intervention, approval, override, or dismissal of a recommendation.
- **Required Information**: `operator_id`, `decision` (`Approve`, `Override`, `Dismiss`), `notes`, `decided_at`.
- **Consumers**: Audit trail, feedback loop, compliance logs.
- **Derivation**: **Human-derived** (user interaction).

---

## 2. Summary Table

| Concept | Purpose | Derived By | Consumed By |
|---|---|---|---|
| `ThreatResult` | Unified Threat Decision | System (Core Aggregator) | CLI, API, UI, Mobile, Extension |
| `ThreatClassification` | Threat Type / Category | Model (ML Ensemble) | `ThreatResult`, UI, CLI |
| `Severity` | Potential Threat Impact | System (Deterministic Rules) | Alerts, Priority Filters |
| `Confidence` | Prediction Certainty | Model (ML Probabilities) | Risk Scoring, Analysts |
| `RiskScore` | Normalized Risk Index (0-100) | System (Risk Engine) | Dashboards, Sorting |
| `Evidence` | Feature Attribution & Proof | Model & System | Analysts, Explainability |
| `ThreatContext` | Network Telemetry Metadata | System (Ingest Parser) | Correlation, Forensics |
| `Recommendation` | Defensive Action Guidance | System (Policy Rules) | Operator Workflows |
| `HumanDecision` | Human Review & Action Approval | Human Operator | Compliance, Audit Trail |
