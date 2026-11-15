# DRISHTI CLI Output Contract & JSON Schema Reference

DRISHTI CLI provides dual presentation formats: Human-Readable Terminal Tables (`pretty`) and Machine-Readable Canonical JSON (`json`).

---

## 1. Required Input Telemetry Schema

Input telemetry files (`.json` or `.jsonl`) must supply a single JSON object or array of objects matching the 10-feature canonical schema:

```json
{
  "protocol": "udp",
  "src_ip": "192.168.1.105",
  "dst_ip": "10.0.0.1",
  "src_port": 44332,
  "dst_port": 53,
  "duration_sec": 150.0,
  "src_bytes": 10500,
  "dst_bytes": 500,
  "src_pkts": 50,
  "dst_pkts": 5
}
```

---

## 2. Terminal Output Format (Default / Pretty)

The default terminal format displays an ASCII header box, incident identity, risk & confidence metrics, progression status, timeline nodes, observable evidence, grounded claims, defensive policy decisions, and human decision status.

```text
╭────────────────────────────────────────────────────────╮
│         DRISHTI CORRELATED SECURITY INCIDENT           │
╰────────────────────────────────────────────────────────╯
Execution Status: [PRODUCTION - LIVE MODEL]
Incident Title  : Correlated Threat Incident — Host 192.168.1.105
Incident ID     : b20e6e64-8001-4331-9ce6-6b36ee1d4ce0
Target Host IP  : 192.168.1.105
Correlation     : SRC_IP_TEMPORAL_WINDOW_60S
Progression     : UNCONFIRMED (Model evidence insufficient for attack chain)
──────────────────────────────────────────────────────────
INCIDENT RISK & CONFIDENCE ASSESSMENT
──────────────────────────────────────────────────────────
  Incident Risk  : 38.8 / 100
  Severity Level : MEDIUM
  Incident Conf. : 44.4%
  Flow Event Count: 3
...
```

---

## 3. Machine-Readable Canonical JSON Schema (`--json`)

When `--json`, `--format json`, or `--format=json` is specified, DRISHTI outputs the raw canonical `Incident` struct directly:

```json
{
  "id": "b20e6e64-8001-4331-9ce6-6b36ee1d4ce0",
  "title": "Correlated Threat Incident — Host 192.168.1.105",
  "src_ip": "192.168.1.105",
  "correlation_heuristic": "SRC_IP_TEMPORAL_WINDOW_60S",
  "progression_status": "None",
  "timeline": [],
  "events": [],
  "incident_confidence": 0.4436464318208435,
  "incident_risk": {
    "value": 38.8,
    "level": "Medium"
  },
  "severity": "Medium",
  "risk_factors": [
    "Entity Correlation: Source IP 192.168.1.105",
    "Peak single-flow risk score (38.8/100)"
  ],
  "evidence": [
    {
      "id": "EV-001",
      "feature_name": "bytes_per_packet_src",
      "observed_value": "50.00",
      "importance_weight": 0.5,
      "direction": "IncreasedRisk",
      "source": "ModelAttribution"
    }
  ],
  "explanation": "Correlated 3 telemetry flows for host 192.168.1.105.",
  "grounded_claims": [
    {
      "claim_text": "[KNOWN] SOTA ensemble model classified traffic as 'Other' with 44.9% statistical confidence.",
      "supporting_evidence_ids": ["EV-001"]
    }
  ],
  "recommendation": {
    "policy_id": "POL-DEFENSE-RULES-v1.0",
    "action_type": "InspectPayload",
    "eligibility": {
      "ProhibitedByPolicy": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
    },
    "summary": "Inspect active traffic sessions from host 192.168.1.105.",
    "rationale": "Moderate-risk incident (38.8/100, Incident Conf: 44.4%). Containment is withheld by policy.",
    "eligible_actions": ["Monitor", "InspectPayload"],
    "blocked_actions": [
      {
        "action": "IsolateHost",
        "reason": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
      }
    ],
    "policy_vocabulary": ["Monitor", "InspectPayload", "IsolateHost"],
    "is_automated_eligible": false
  },
  "audit_trail": {
    "incident_id": "b20e6e64-8001-4331-9ce6-6b36ee1d4ce0",
    "policy_id": "POL-DEFENSE-RULES-v1.0",
    "evaluated_at": "2026-09-12T15:37:28.861205Z",
    "eligible_actions": ["Monitor", "InspectPayload"],
    "blocked_actions": [
      {
        "action": "IsolateHost",
        "reason": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
      }
    ],
    "selected_action": "InspectPayload",
    "eligibility": {
      "ProhibitedByPolicy": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
    },
    "policy_rationale": "Moderate-risk incident (38.8/100, Incident Conf: 44.4%). Containment is withheld by policy.",
    "human_decision": null
  },
  "human_decision": null,
  "execution_mode": "Production"
}
```
