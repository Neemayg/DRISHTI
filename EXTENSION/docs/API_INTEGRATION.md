# DRISHTI API Integration

## Endpoint Assumptions
The extension assumes a local or remotely hosted DRISHTI API service is running. 
Default MVP Endpoint: `http://localhost:5000/api/threat/current`

## Request Format
**Method:** `GET`
**Headers:** 
- `Content-Type: application/json`

*(For scanning specific data in future iterations, a `POST` request with the telemetry payload will be used).*

## Response Format (ThreatResult Contract)
The extension expects a JSON payload matching the DRISHTI ML engine output:
```json
{
  "is_malicious": true,
  "threat_classification": "Exploitation",
  "confidence_score": 0.5546,
  "risk_level": "Medium",
  "explanation": [
    "High bytes_per_packet_src (100.00) strongly influenced the model."
  ],
  "recommendation": "Isolate the affected host and block the source IP.",
  "model_version": "SOTA-MAX-v4.0"
}
```

## Authentication
- **MVP:** No authentication for local API.
- **Future:** API Key passed in `Authorization: Bearer <token>` header.

## Errors & Timeout
- The extension enforces a 5-second timeout on API calls.
- HTTP `500` or `404` errors are caught and surfaced to the UI as "DRISHTI Service Unavailable".

## Offline Behavior
The extension itself loads offline, but will indicate "No connection to DRISHTI intelligence" if the backend is unreachable.
