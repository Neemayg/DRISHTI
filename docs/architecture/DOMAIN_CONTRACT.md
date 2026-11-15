# DRISHTI Domain Contract Specification

This document defines the canonical domain models exposed by `drishti-domain`. All delivery surfaces (**Rust CLI**, **Web Application**, **Mobile Apps**, **Extensions**) consume and render these exact data structures without reimplementing domain or security logic.

---

## 1. Domain Object Hierarchy

```
Incident
 ├── id: Uuid
 ├── title: String
 ├── src_ip: Option<String>
 ├── correlation_heuristic: String
 ├── progression_status: ProgressionStatus
 ├── timeline: Vec<TimelineNode>
 ├── events: Vec<ThreatResult>
 ├── incident_confidence: Confidence
 ├── incident_risk: RiskScore
 ├── severity: Severity
 ├── risk_factors: Vec<String>
 ├── evidence: Vec<Evidence>
 ├── explanation: String
 ├── grounded_claims: Vec<GroundedClaim>
 ├── recommendation: Recommendation
 ├── audit_trail: AuditTrail
 ├── human_decision: Option<HumanDecision>
 └── execution_mode: ExecutionMode
```

---

## 2. Core Struct & Enum Definitions

### 2.1 `ThreatResult` (Single Telemetry Analysis)
Represents the decision package generated for an individual telemetry flow.
- `id`: `Uuid` (v4)
- `timestamp`: `DateTime<Utc>` (ISO-8601)
- `context`: `ThreatContext`
- `classification`: `ThreatClassification`
- `severity`: `Severity`
- `confidence`: `Confidence` (Clamped `0.0` - `1.0`)
- `risk_score`: `RiskScore` (Calculated `0.0` - `100.0`)
- `risk_factors`: `Vec<String>`
- `evidence`: `Vec<Evidence>`
- `explanation`: `String`
- `grounded_claims`: `Vec<GroundedClaim>`
- `recommendation`: `Recommendation`
- `human_decision`: `Option<HumanDecision>`
- `execution_mode`: `ExecutionMode` (`Production` | `MockSkeleton`)

### 2.2 `Incident` (Multi-Event Correlated Threat)
Represents a correlated incident across chronologically grouped telemetry flows.
- `incident_confidence`: Decoupled incident-level confidence computed across flow events, incorporating progression validation multipliers (`1.15` when confirmed, `0.85` when unconfirmed).
- `incident_risk`: Risk score representing overall incident threat index.
- `progression_status`: `Confirmed` | `Unconfirmed` | `None`.
- `timeline`: Chronological list of `TimelineNode` items representing attack stages (`Reconnaissance`, `Scanning`, `ExploitationAttempt`, `DataExfiltration`, `ContextEvent`, `Unspecified`).

### 2.3 `Evidence` & `GroundedClaim`
- `Evidence`: `id` (`EV-001`), `feature_name`, `observed_value`, `importance_weight`, `direction` (`IncreasedRisk` | `DecreasedRisk`), `source` (`ModelAttribution` | `TelemetryContext`).
- `GroundedClaim`: `claim_text` prefixed with `[KNOWN]`, `[INFERRED]`, or `[UNCERTAIN]`, explicitly bound to supporting evidence IDs via `supporting_evidence_ids`.

---

## 3. Client Implementation Rules
1. **Zero Domain Logic Re-implementation**: Clients MUST NOT calculate risk scores, infer progression status, or evaluate defensive action eligibility.
2. **Canonical JSON Consistency**: All API endpoints and IPC serializers MUST emit the exact JSON schema produced by `serde_json::to_string_pretty(&incident)`.
