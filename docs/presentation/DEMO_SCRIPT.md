# DRISHTI CLI Judge Presentation Script

This script provides step-by-step guidance for presenting the DRISHTI CLI during hackathon judging. Each step links directly to Problem Statement 6 (PS-6) requirements.

---

## Presentation Walkthrough

### Step 1: Version & Distributable Binary Verification
- **Command**:
  ```bash
  drishti --version
  ```
- **Presenter Narrative**:
  > "DRISHTI is built as a compiled, zero-dependency native Rust binary. Here we confirm we are running the release build `v0.1.0`."
- **PS-6 Alignment**: High-performance, production-ready developer tooling.

---

### Step 2: System Diagnostics & Real ML Environment Dry-Run
- **Command**:
  ```bash
  drishti doctor
  ```
- **Presenter Narrative**:
  > "Before running security analysis, `drishti doctor` inspects our environment. It verifies Python 3, ML script paths, SOTA ensemble model pickle availability, feature schema compatibility, and executes a live prediction dry-run. As you can see, our system status is READY."
- **PS-6 Alignment**: Transparent diagnostics, reliable ML execution boundary, robust error handling.

---

### Step 3: Real ML Analysis & Human Terminal Presentation
- **Command**:
  ```bash
  drishti analyze data/samples/valid_progression_incident.json
  ```
- **Presenter Narrative**:
  > "Now we run `drishti analyze` on network telemetry. Note the header: `[PRODUCTION - LIVE MODEL]`. The CLI delegates flow features to our Python SOTA ensemble (XGBoost, CatBoost, LightGBM) to classify raw flows.
  >
  > Next, our Rust engine correlates multiple flows into a unified Threat Incident targeting host `192.168.1.105`.
  >
  > Notice our multi-stage risk engine: Raw model confidence was ~36%, but after multi-flow correlation and decay, overall Incident Confidence is 44.4%, yielding a Risk Score of 38.8/100 (Medium Severity).
  >
  > Critically, because flow stages were out of order, progression status is marked `UNCONFIRMED` rather than falsely claiming a multi-stage attack chain.
  >
  > Look at the Defensive Policy section: For this Medium risk incident with 44.4% confidence, our policy permits payload inspection (`InspectPayload`) and monitoring (`Monitor`). However, host isolation (`IsolateHost`) is **BLOCKED** with an explicit reason: incident confidence is below our 65.0% safety threshold.
  >
  > Finally, notice the human approval gate: DRISHTI provides human-in-the-loop governance—no disruptive action is taken without operator signoff."
- **PS-6 Alignment**: Multi-flow correlation, SOTA ML classification, risk scoring, evidence attribution, deterministic policy authorization, safety thresholds, human approval.

---

### Step 4: Machine Interface & Canonical JSON Output
- **Command**:
  ```bash
  drishti analyze data/samples/valid_progression_incident.json --json
  ```
- **Presenter Narrative**:
  > "For integration into Web UIs, Extensions, or SIEM pipelines, the `--json` flag outputs the exact same canonical `Incident` domain object directly to standard output. The schema contains complete evidence arrays, grounded claims, and human decision state."
- **PS-6 Alignment**: Machine integration, canonical contract presentation, seamless UI/extension compatibility.

---

### Step 5: Graceful Error Handling & Deterministic Exit Codes
- **Command**:
  ```bash
  drishti analyze missing_file.json
  ```
- **Presenter Narrative**:
  > "When presented with invalid input or missing files, DRISHTI fails safely with clean stderr isolation and precise exit codes (Code 2 for input validation errors, Code 1 for usage errors, Code 3 for ML engine failures)."
- **PS-6 Alignment**: Input safety, deterministic failure semantics, pipeline reliability.

---

## Fallback & Troubleshooting Matrix

| Issue | Cause | Presentation Fallback |
| :--- | :--- | :--- |
| `python3` command not found | Missing Python environment | Run `drishti analyze <fixture> --mock` to demonstrate offline Rust engine mode. |
| Model pickle file missing | Unextracted ML artifacts | Run `drishti doctor` to show explicit diagnostic warning pinpointing missing model files. |
| Malformed input file | Invalid JSON schema | Show DRISHTI's pre-flight ingest validation error catching malformed JSON with Exit Code 2. |
