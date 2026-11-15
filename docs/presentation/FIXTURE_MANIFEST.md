# DRISHTI Fixture Manifest

This manifest documents the authoritative test fixtures used during evaluation, testing, and judge demonstrations.

---

## Fixture 1: `data/samples/valid_progression_incident.json`

- **Purpose**: Official Golden Path telemetry fixture representing multi-flow network activity targeting a single host.
- **Fixture Path**: `data/samples/valid_progression_incident.json`
- **Flow Count**: 3 network flows (`tcp` / `udp` / `icmp` traffic)
- **Target Host IP**: `192.168.1.105`

### Empirically Verified Model & Security Results

| Dimension | Verified Value | Rationale |
| :--- | :--- | :--- |
| **Execution Mode** | Live SOTA Ensemble (`PythonModelAdapter`) | Invokes real XGBoost + CatBoost + LightGBM models via Python 3 |
| **Flow Classifications** | `Other` (Exploit Phase), `Normal`, `Other` | Classifications output by ensemble models |
| **Raw Model Confidence** | ~36.1% average | Model confidence score |
| **Incident Confidence** | **44.4%** (`0.4436`) | Scaled incident-level confidence after multi-flow weighting |
| **Incident Risk Score** | **38.8 / 100** | Multi-factor risk calculation |
| **Severity Level** | **Medium** | Derived from risk score band |
| **Progression Status** | **UNCONFIRMED** | Non-consecutive attack chain stages prevent false progression claim |
| **Policy ID** | `POL-DEFENSE-RULES-v1.0` | Active defense rule suite |
| **Suggested Action** | `InspectPayload` | Recommended defense action |
| **Eligible Actions** | `Monitor`, `InspectPayload` | Actions authorized under Medium risk / 44.4% confidence |
| **Blocked Action** | `IsolateHost` | **Blocked**: Incident confidence (44.4%) < required safety threshold (65.0%) |
| **Human Decision State**| `WAITING FOR HUMAN APPROVAL` (`null`) | Human operator authorization required before action execution |

---

## Fixture 2: `data/samples/invalid_json.json`

- **Purpose**: Ingest error validation test fixture.
- **Content**: Malformed JSON syntax (`{ invalid_json...`).
- **Expected Outcome**: Pre-flight validation fails with Exit Code **`2`** (`CLI_ERROR_PARSE`) and stderr error message.

---

## Fixture 3: `data/samples/unsupported_extension.txt`

- **Purpose**: File extension validation test fixture.
- **Content**: Plain text telemetry file.
- **Expected Outcome**: Ingest pre-flight fails with Exit Code **`2`** (`CLI_ERROR_INPUT`) stating `.txt` extension is unsupported.
