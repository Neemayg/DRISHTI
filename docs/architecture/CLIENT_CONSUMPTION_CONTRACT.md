# DRISHTI Client Consumption Contract Specification

This document defines the strict rules governing how delivery clients (**Rust CLI**, **Web Application**, **Mobile Apps**, **Extensions**) MUST consume and render DRISHTI canonical security decisions.

---

## 1. Core Rule: Zero Client Security Reinterpretation

> [!IMPORTANT]
> **No client is allowed to derive security truth independently when the canonical contract already provides it.**

Delivery surfaces MUST NOT:
- Recalculate risk scores, severity thresholds, or confidence values (e.g. `if confidence > 0.65 show High Risk`).
- Infer or re-evaluate policy action eligibility (`eligible_actions` vs `blocked_actions`).
- Re-interpret attack progression status (`Confirmed` vs `Unconfirmed`).
- Fabricate grounded evidence claims or alter evidence provenance tags (`[KNOWN]`, `[INFERRED]`, `[UNCERTAIN]`).

Delivery surfaces MUST:
- Render canonical risk scores, severity levels, grounded claims, and policy rationale directly from the `Incident` / `ThreatResult` domain objects.
- Preserve explicit policy boundaries (`eligible_actions`, `blocked_actions`, `policy_vocabulary`).
- Display human decision status without bypassing explicit human authority gates (`WAITING FOR HUMAN APPROVAL`).

---

## 2. Operator Choice Semantics (`HumanDecision`)

All delivery clients MUST implement identical semantics for human operator interventions:

| Operator Choice | Action Semantics | UI / Workflow Treatment |
|---|---|---|
| **`Approve`** | Accept the policy-recommended action. | Schedules execution of `recommendation.action_type`. |
| **`Override`** | Human intentionally selects a different permitted/authorized behavior from `eligible_actions`. | Prompts operator to select an alternative action from `eligible_actions` and records override rationale. |
| **`Dismiss`** | Reject/close the current recommendation without executing any defensive action. | Marks incident decision as dismissed/closed, recording operator notes into `AuditTrail`. |

---

## 3. Surface Responsibilities

### 3.1 Rust CLI (`drishti-cli`)
- **Role**: Primary developer, automated CI/CD, and server-side forensic inspection tool.
- **Requirements**:
  - Renders pretty terminal tables and canonical raw JSON (`--json`).
  - Implements full command-line flag handling without local state mutation.

### 3.2 Web Application (`apps/drishti-web`)
- **Role**: Rich interactive SOC analyst dashboard and forensic investigation console.
- **Requirements**:
  - Visualizes threat progression timelines, structured evidence graphs, and policy eligibility badges.
  - Exposes interactive `[ APPROVE ]`, `[ OVERRIDE ]`, `[ DISMISS ]` decision modals.

### 3.3 Mobile Application (`apps/drishti-mobile`)
- **Role**: On-call security lead triage and emergency approval surface.
- **Requirements**:
  - High-level threat card display (Risk, Severity, Grounded Rationale).
  - Push-notification approval workflow for critical actions.

### 3.4 Extension / Integration Layer (`apps/drishti-extension`)
- **Role**: Embeddable security intelligence sidecar / browser / IDE widget.
- **Requirements**:
  - Consumes identical JSON API payloads to render contextual threat badges and quick decision prompts.
