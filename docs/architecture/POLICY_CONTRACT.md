# DRISHTI Defensive Policy Contract Specification

This document defines the deterministic policy engine contract implemented in `drishti-recommend`.

---

## 1. Policy Principles

1. **Deterministic Evaluation**: Policy rules are strictly code-driven (`POL-DEFENSE-RULES-v1.0`). LLMs and non-deterministic prompts NEVER dictate action eligibility or host isolation.
2. **Conservative Degradation**: In the presence of low confidence (`< 65%`), low risk (`< 65.0`), or unconfirmed attack progression, aggressive actions (such as `IsolateHost`) are prohibited by policy and automatically degraded to safe observational actions (`InspectPayload` or `Monitor`).

---

## 2. Policy Action Vocabulary vs. Eligibility Semantics

To eliminate ambiguity across delivery surfaces:

- **`policy_vocabulary`**: List of all valid defensive actions defined in the policy matrix (`[Monitor, InspectPayload, IsolateHost]`).
- **`eligible_actions`**: Actions currently permitted by policy rule constraints for this specific incident state (e.g. `[Monitor, InspectPayload]`).
- **`blocked_actions`**: Actions explicitly prohibited by policy, paired with exact constraint rationale:
  ```json
  [
    {
      "action": "IsolateHost",
      "reason": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
    }
  ]
  ```

---

## 3. Canonical Policy JSON Contract

```json
{
  "recommendation": {
    "policy_id": "POL-DEFENSE-RULES-v1.0",
    "action_type": "InspectPayload",
    "eligibility": {
      "ProhibitedByPolicy": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
    },
    "summary": "Inspect active traffic sessions from host 192.168.1.105.",
    "rationale": "Moderate-risk incident (38.8/100, Incident Conf: 44.4%). Containment is withheld by policy.",
    "eligible_actions": [
      "Monitor",
      "InspectPayload"
    ],
    "blocked_actions": [
      {
        "action": "IsolateHost",
        "reason": "Host isolation prohibited: Incident confidence (44.4%) is below the 65.0% threshold."
      }
    ],
    "policy_vocabulary": [
      "Monitor",
      "InspectPayload",
      "IsolateHost"
    ],
    "is_automated_eligible": false
  },
  "audit_trail": {
    "incident_id": "5ddb6cf6-6d4b-4195-8d01-a5062bff43c6",
    "policy_id": "POL-DEFENSE-RULES-v1.0",
    "evaluated_at": "2026-09-12T20:38:00Z",
    "eligible_actions": [
      "Monitor",
      "InspectPayload"
    ],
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
  }
}
```
