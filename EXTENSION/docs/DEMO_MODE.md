# DRISHTI Demo Mode

## Purpose
The IBM BOB National Hackathon pitch requires a guaranteed working demonstration. If the local Rust DRISHTI service crashes or is unavailable during the presentation, the extension must fall back to a deterministic, tested demo fixture.

## Activation
Demo Mode is triggered by setting a local extension preference.
1. Right-click the extension icon -> Options (to be implemented).
2. Toggle "Enable Demo Mode".
*Alternative MVP Implementation:* If the `fetch()` to `http://localhost:5000/api/threat/current` fails or times out after 3 seconds, the extension automatically falls back to Demo Mode and explicitly marks the UI with a `[DEMO MODE]` badge.

## Demo Fixture Data
The demo data represents the "Reconnaissance" golden path:

```json
{
  "incident_id": "INC-DEMO-001",
  "timestamp": "2026-09-12T10:00:00Z",
  "classification": "Reconnaissance",
  "severity": "HIGH",
  "confidence": 0.94,
  "risk_score": 87,
  "evidence": [
    "High bytes_per_packet_src (210.00)",
    "Anomalous packet frequency (0.37/sec)",
    "Sustained port scanning behavior detected"
  ],
  "related_events": ["INC-098", "INC-099"],
  "explanation": "The source IP is systematically probing external ports without establishing full TCP handshakes, matching standard Nmap reconnaissance patterns.",
  "recommendation": "Block source IP at the perimeter firewall and investigate internal target hosts.",
  "decision_state": "PENDING"
}
```

## Constraints
- Demo Mode MUST be visually distinguishable from live production mode. A yellow `DEMO DATA` badge must be rendered in the header.
- Demo mode does not send human decisions to the backend; it visually simulates the button click state locally.
