# DRISHTI CLI Golden Path Reference

The **DRISHTI CLI Golden Path** is the canonical, 4-command demonstration workflow for judges and developers. It proves end-to-end execution from binary diagnostic checks through real SOTA ML inference, incident correlation, risk scoring, evidence attribution, and policy authorization.

---

## 1. The Four Golden Commands

```bash
# Command 1: Version & Release Verification
drishti --version

# Command 2: System Diagnostic & ML Runtime Readiness Dry-Run
drishti doctor

# Command 3: Real ML Threat Incident Analysis (Human Interface)
drishti analyze data/samples/valid_progression_incident.json

# Command 4: Canonical Machine Incident Output (Web / SIEM / API Interface)
drishti analyze data/samples/valid_progression_incident.json --json
```

---

## 2. Command-by-Command Breakdown

### Command 1: `drishti --version`
- **Purpose**: Verifies binary build integrity and standard product versioning.
- **Expected Output**: `drishti 0.1.0` (Exit Code `0`).

---

### Command 2: `drishti doctor`
- **Purpose**: Executes a read-only environment check verifying Python 3, ML script path, model pickle presence, and runs a live ML model predict dry-run.
- **Expected Output**:
  - `CLI runtime: drishti 0.1.0 (mac)`
  - `Configuration: Resolved (Source: Built-in Defaults)`
  - `Python interpreter: python3 (...)`
  - `ML inference script: ML/data_pipeline/inference.py`
  - `Model artifacts: SOTA Ensemble artifacts present`
  - `Feature schema: 10-Feature Telemetry Schema v1.0.0`
  - `Real ML inference: Predict dry-run OK`
  - `STATUS: READY` (Exit Code `0`).

---

### Command 3: `drishti analyze data/samples/valid_progression_incident.json`
- **Purpose**: Analyzes network telemetry file using the real Python SOTA ensemble (`XGBoost`, `CatBoost`, `LightGBM`), correlates multi-flow telemetry, computes confidence and risk scores, grounds natural language claims in evidence, evaluates policy, and renders a pretty ASCII terminal interface.
- **Expected Output Highlights**:
  - `Execution Status: [PRODUCTION - LIVE MODEL]`
  - `Target Host IP  : 192.168.1.105`
  - `Classification  : Other / Exploit Phase`
  - `Incident Conf.  : 44.4%`
  - `Incident Risk  : 38.8 / 100`
  - `Progression     : UNCONFIRMED`
  - `Policy ID        : POL-DEFENSE-RULES-v1.0`
  - `Suggested Action : InspectPayload`
  - `Eligible Actions : Monitor, InspectPayload`
  - `Blocked Action   : IsolateHost (Reason: Incident confidence (44.4%) is below safety threshold (65.0%))`
  - `Human Approval   : WAITING FOR HUMAN APPROVAL` (Exit Code `0`).

---

### Command 4: `drishti analyze data/samples/valid_progression_incident.json --json`
- **Purpose**: Emits canonical machine JSON object directly to `stdout` for downstream integration (Web UI, Extension, Mobile).
- **Expected Output**: Raw JSON object containing `incident_id`, `threat_level`, `incident_confidence`, `incident_risk`, `evidence`, `grounded_claims`, `recommendation`, `human_decision: null`. (Exit Code `0`).

---

## 3. Safe Failure Demonstration

To verify input safety and deterministic exit codes:

```bash
# Non-existent input file (Exit Code 2: Telemetry Input / Validation Error)
drishti analyze nonexistent_telemetry.json
# Error Output: Error: File not found: 'nonexistent_telemetry.json'

# Invalid format value (Exit Code 1: Usage / CLI Argument Error)
drishti analyze data/samples/valid_progression_incident.json --format xml
# Error Output: Error: Invalid format 'xml'. Supported options: 'json', 'pretty'.
```
