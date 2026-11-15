# DRISHTI Engineering Golden Path Specification

The Golden Path defines the canonical execution pipeline for DRISHTI. Every component in the repository MUST adhere to this integration sequence.

---

## 1. Initial MVP Pipeline (CH0 - CH1)

```text
  Telemetry Input (JSON / PCAP / Stream)
                    │
                    ▼
           1. Ingest & Parse
           (drishti-ingest)
                    │
                    ▼
            2. Normalize
        (Standard Flow Schema)
                    │
                    ▼
           3. Inference Engine
      (drishti-inference contract)
                    │
                    ▼
          4. ThreatResult Construct
           (drishti-domain)
                    │
                    ▼
          5. Output Renderer
           (drishti-output)
```

---

## 2. Extended Decision Pipeline (Long-Term Product Architecture)

```text
            ThreatResult
                 │
                 ▼
          6. Risk Scoring
       (Severity & Policy Rules)
                 │
                 ▼
          7. Evidence Extraction
      (Feature Attribution Factors)
                 │
                 ▼
          8. Explanation Generation
      (Grounded Natural Language)
                 │
                 ▼
         9. Recommendation Engine
      (Actionable Defensive Steps)
                 │
                 ▼
        10. Human Decision Authority
      (Operator Review / Approval)
```

---

## 3. Component Obligations Along the Golden Path

| Stage | Responsible Component | Input | Output | Contract Guarantee |
|---|---|---|---|---|
| 1. Ingest | `drishti-ingest` | Raw File / Stream | Parsed Telemetry Struct | Fails cleanly on corrupt JSON/telemetry |
| 2. Normalize | `drishti-ingest` | Parsed Telemetry | `TelemetryInput` | Zero missing fields; derived defaults applied |
| 3. Inference | `drishti-inference` | `TelemetryInput` | `InferenceOutput` | Pure trait invocation; no CLI or UI dependencies |
| 4. Domain Construct | `drishti-core` | `InferenceOutput` | `ThreatResult` | Enforces domain validation rules |
| 5. Output | `drishti-output` | `ThreatResult` | Formatted Terminal / JSON | Non-destructive; pure rendering |
