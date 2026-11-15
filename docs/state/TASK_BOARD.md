# DRISHTI Task Board

## Checkpoint CH0 Tasks (COMPLETED)
- [x] **CH0-01**: Repository Forensic Audit (`docs/engineering/CODEBASE_AUDIT.md`)
- [x] **CH0-02**: Rust Workspace Bootstrap (`Cargo.toml`, `apps/drishti-cli`, `crates/drishti-*`)
- [x] **CH0-03**: Domain Contract Specification (`docs/architecture/DOMAIN_MODEL.md`)
- [x] **CH0-04**: CLI Specification (`docs/cli/CLI_SPEC.md`)
- [x] **CH0-05**: ML Integration Contract Placeholder (`docs/ai/ML_MODEL_CONTRACT.md`)
- [x] **CH0-06**: Dependency & Boundary Rules (`docs/architecture/DEPENDENCY_RULES.md`)
- [x] **CH0-07**: Engineering Golden Path (`docs/engineering/GOLDEN_PATH.md`)

## Checkpoint CH1 Tasks (COMPLETED)
- [x] **CH1-01**: Portability Fix in `ML/data_pipeline/inference.py`
- [x] **CH1-02**: Finalize ML Contract (`docs/ai/ML_MODEL_CONTRACT.md`)
- [x] **CH1-03**: Define Machine-Readable IPC Interface (`docs/ai/ML_INFERENCE_INTERFACE.md`)
- [x] **CH1-04**: Implement Rust `PythonModelAdapter` Subprocess Driver (`crates/drishti-inference`)
- [x] **CH1-05**: Wire Real Inference Path into CLI (`drishti analyze`)

## Checkpoint CH2 Tasks (COMPLETED - 9.3/10)
- [x] **CH2-01**: Deterministic Risk & Severity Engine in `drishti-risk`
- [x] **CH2-02**: Decouple Model Confidence from Threat Risk
- [x] **CH2-03**: Map `Other` cleanly to `ThreatCategory::Other`
- [x] **CH2-04**: Separate Evidence from Explanation
- [x] **CH2-05**: Track Technical Debts (`TD-CH2-01`, `TD-CH2-02`)

## Checkpoint CH3 Tasks (COMPLETED - 8.6/10)
- [x] **CH3-01**: Multi-Event Correlation Engine (`crates/drishti-correlate`)
- [x] **CH3-02**: Attack Progression Timeline Mapping
- [x] **CH3-03**: Unified Incident Risk Scoring
- [x] **CH3-04**: Batch Telemetry Ingest & Fixture (`data/samples/multi_event_incident.json`)
- [x] **CH3-05**: CLI Correlated Incident Presentation & Timeline Visualization

## Checkpoint CH4 Tasks (COMPLETED)
- [x] **CH4-01**: Structured Evidence Schema (`crates/drishti-evidence`, `TD-CH2-01`)
- [x] **CH4-02**: Grounded Claims & Evidence Provenance Tracking (`[Ref: EV-001]`)
- [x] **CH4-03**: Progression Validation & Honest Status (`Progression: Unconfirmed`, `TD-CH3-01` - `TD-CH3-04`)
- [x] **CH4-04**: Non-Intrusive `Normal` Flow Treatment as `ContextEvent` (`TD-CH3-02`)
- [x] **CH4-05**: Entity Correlation Heuristic Documentation (`TD-CH3-05`)

## Checkpoint CH5 Tasks (COMPLETED)
- [x] **CH5-01**: Document & Track Technical Debts (`TD-CH4-01` through `TD-CH4-04`)
- [x] **CH5-02**: Decouple Event Confidence from Unified Incident Confidence (`incident_confidence`)
- [x] **CH5-03**: Implement Deterministic Policy Engine (`crates/drishti-recommend`, `evaluate_defensive_policy`)
- [x] **CH5-04**: Enforce Explicit Action Eligibility Rules (`PermittedWaitingApproval` vs `ProhibitedByPolicy`)
- [x] **CH5-05**: Human Decision & Auditable Decision Records (`AuditTrail`, `HumanDecision`)
- [x] **CH5-06**: Demonstration Scenario Fixtures (`valid_progression_incident.json`, `ambiguous_incident.json`)
- [x] **CH5-07**: Update Terminal & JSON Renderers (`Incident Confidence`, `Policy Engine`, `Audit Trail`)

## Checkpoint CH6 Tasks (COMPLETED - 9.7/10)
- [x] **CH6-01**: Formally Document `DOMAIN_CONTRACT.md`, `DECISION_CONTRACT.md`, and `POLICY_CONTRACT.md`
- [x] **CH6-02**: Disambiguate Policy Vocabulary vs Action Eligibility (`policy_vocabulary`, `eligible_actions`, `blocked_actions`)
- [x] **CH6-03**: Create `CLIENT_CONSUMPTION_CONTRACT.md` (Multi-Surface Consumption Rules)
- [x] **CH6-04**: Formally Define `HumanDecision` Operator Choices (`Approve`, `Override`, `Dismiss`)

## Checkpoint CH7 Tasks (IN PROGRESS)
- [ ] **CH7-01**: CLI Product Hardening & Golden Path Verification (`drishti-cli`)
- [ ] **CH7-02**: Web Application Integration against Canonical Contracts (`apps/drishti-web`)
- [ ] **CH7-03**: Mobile Application Contract Alignment (`apps/drishti-mobile`)
- [ ] **CH7-04**: Extension / Sidecar Layer Integration (`apps/drishti-extension`)
