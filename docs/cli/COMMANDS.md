# DRISHTI CLI Command Reference

This document provides complete documentation for all commands implemented in `drishti-cli`.

---

## 1. `drishti analyze`

Analyzes network security telemetry input files (`.json` or `.jsonl`) and executes the full intelligence pipeline: ingest pre-flight $\rightarrow$ SOTA ML inference $\rightarrow$ threat classification $\rightarrow$ multi-flow correlation $\rightarrow$ risk scoring $\rightarrow$ evidence attribution $\rightarrow$ defensive policy authorization.

### Usage
```bash
drishti analyze <input_file> [FLAGS]
```

### Flags
- `--json`: Output raw canonical JSON to `stdout`.
- `--format json` / `--format=json`: Output raw canonical JSON to `stdout`.
- `--format pretty` / `--format=pretty`: Output formatted ASCII terminal tables to `stdout` (default).
- `--mock`: Force mock fixture engine mode (bypasses Python model for offline testing).

### Examples
```bash
# Analyze telemetry batch with pretty terminal output
drishti analyze data/samples/valid_progression_incident.json

# Analyze telemetry batch and output canonical JSON for Web / SIEM consumption
drishti analyze data/samples/valid_progression_incident.json --json

# Run analysis using explicit format flag
drishti analyze data/samples/valid_progression_incident.json --format json
```

---

## 2. `drishti doctor`

Executes a read-only system readiness diagnostic suite. Inspects CLI runtime, active configuration, Python environment, ML inference script, model artifact availability, feature schema compatibility, and performs a live ML predict dry-run.

### Usage
```bash
drishti doctor [FLAGS]
```

### Flags
- `--json`: Output structured machine-readable diagnostic JSON report.

### Examples
```bash
# Terminal diagnostic check
drishti doctor

# Machine diagnostic report
drishti doctor --json
```

---

## 3. `drishti --help` / `-h`

Displays usage summary, available commands, and flags.

### Usage
```bash
drishti --help
```

---

## 4. `drishti --version` / `-v`

Displays current CLI version string.

### Usage
```bash
drishti --version
```
**Output**: `drishti 0.1.0`
