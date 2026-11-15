# DRISHTI Dependency & Architectural Boundary Rules

This document establishes the strict architectural boundaries and dependency directions for DRISHTI.

## 1. Architectural Overview & Dependency Graph

```text
                  ┌─────────────────┐
                  │   drishti-cli   │ (Application Surface)
                  └────────┬────────┘
                           │
                           ▼
                  ┌─────────────────┐
                  │  drishti-core   │ (Orchestrator Layer)
                  └───┬────┬────┬───┘
                      │    │    │
       ┌──────────────┘    │    └──────────────┐
       ▼                   ▼                   ▼
┌──────────────┐   ┌──────────────┐   ┌──────────────────┐
│drishti-ingest│   │drishti-domain│   │drishti-inference │
└──────────────┘   └───────▲──────┘   └──────────────────┘
                           │
                           │ (renders domain types)
                   ┌───────┴──────┐
                   │drishti-output│
                   └──────────────┘
```

---

## 2. Allowed Direction

1. **`drishti-cli` → `drishti-core` → `drishti-domain`**
   - The CLI application binary depends on `drishti-core` to invoke orchestrations and `drishti-domain` for shared types.
2. **`drishti-core` → `drishti-ingest`**
   - `drishti-core` uses `drishti-ingest` to read and normalize raw network telemetry into standard domain events.
3. **`drishti-core` → `drishti-inference`**
   - `drishti-core` uses the abstract `InferenceEngine` trait in `drishti-inference` to request threat predictions.
4. **`drishti-output` renders `drishti-domain` types**
   - Formatting and terminal rendering crates consume domain structures to format output without mutating domain logic.

---

## 3. Forbidden Coupling Rules

### Rule 1: `drishti-domain` MUST NOT depend on `drishti-cli` or `drishti-core` or UI.
- **Why**: Domain models (`ThreatResult`, `Severity`, `Confidence`, `RiskScore`) represent business and security truth. They must remain pure, highly reusable, and compile independently of CLI flags, web servers, or presentation frameworks.

### Rule 2: `drishti-cli` MUST NOT contain ML model implementations.
- **Why**: The CLI is a user interaction surface. Embedding ML runtime/model math directly inside the CLI binary violates single responsibility, prevents reusing the model across API/Web surfaces, and bloats client code.

### Rule 3: Model implementations MUST NOT know about terminal or UI rendering.
- **Why**: The ML inference engine outputs structured prediction metadata (JSON / domain structs). It must have zero knowledge of ANSI colors, terminal tables, or HTML elements.

### Rule 4: Frontend & Clients MUST NOT own ML inference.
- **Why**: Clients (Web, Mobile, Extension) are presentation layers. Inference must happen through a centralized, sovereign-capable backend or local service contract.

### Rule 5: Future Web, Mobile, and Extension MUST consume identical Domain / API contracts.
- **Why**: Ensuring all surfaces consume identical `ThreatResult` contracts prevents drift and guarantees consistent threat scoring across CLI, Web UI, and Mobile apps.

---

## 4. Architectural Verification

Cargo workspace rules and unit tests enforce that:
- `crates/drishti-domain/Cargo.toml` lists zero dependencies on internal workspace crates.
- Cyclic dependencies are prohibited by Cargo build configuration.
