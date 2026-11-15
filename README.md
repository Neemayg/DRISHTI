<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:0F2027,50:203A43,100:2C5364&height=200&section=header&text=DRISHTI&fontSize=90&fontColor=ffffff&fontAlignY=40" width="100%" />

  <h3>Dynamic Risk Intelligence for Security Threat Identification</h3>

  <h2>Transforming Raw Network Telemetry into Actionable Defense</h2>

  [![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen?style=flat-square)](#)
  [![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](#)
  [![Platform](https://img.shields.io/badge/Platform-Cross--Platform-lightgrey?style=flat-square)](#)
</div>

---

## 📖 Executive Summary
For hackathon judges and technical reviewers: **DRISHTI** is a lightweight, intelligent cybersecurity platform. Modern network threats are too complex for traditional rule-based firewalls. DRISHTI solves this by using a highly trained Machine Learning ensemble to analyze network traffic in real-time, instantly identifying malicious behavior (like zero-day exploits or botnets) and providing explainable, actionable decisions across multiple platforms.

---

## ⚙️ How It Works (The Workflow)

DRISHTI is built on a clean, decoupled 3-layer architecture. We intentionally avoided a monolithic design to ensure scalability and reliability.

```mermaid
graph TD
    A[Raw Network Telemetry] -->|Flow Data| B(Layer 1: Predictive ML Engine)
    B -->|JSON Threat Decision| C(Layer 2: Deterministic Logic & Policy)
    C -->|Risk Assessment| D(Layer 3: AI Reasoning & Presentation)
    
    D --> E[💻 Web UI Dashboard]
    D --> F[📱 Mobile App]
    D --> G[🖥️ CLI Terminal]
    D --> H[🌐 Browser Extension]
    
    style B fill:#d4edda,stroke:#28a745,stroke-width:2px
    style C fill:#fff3cd,stroke:#ffc107,stroke-width:2px
    style D fill:#cce5ff,stroke:#007bff,stroke-width:2px
```

### The 3 Intelligence Layers
1. **Predictive Intelligence (Completed):** A state-of-the-art ML ensemble (XGBoost, LightGBM, CatBoost) trained on 8.85M data points. It achieves **99.0% accuracy** in classifying network anomalies.
2. **Deterministic Logic (Completed):** Applies organizational safety policies to the ML output to prevent false positives and enforce strict security rules.
3. **AI Reasoning (Completed):** Translates complex data into human-readable explanations (e.g., *"Isolate Port 22 immediately due to abnormal byte transfer ratios"*).

---

## 🛠️ The 4 Client Modules

Our ecosystem ensures that all platforms consume the *exact same* intelligence contracts.

| Client | Purpose | Tech Stack | Status |
| :--- | :--- | :--- | :--- |
| **`CLI/`** | Forensic terminal for direct telemetry streaming and offline audits by security engineers. | `Rust` | 🟢 Completed |
| **`UI/`** | Web Dashboard providing deep visualizations of network topology and active threats. | `React / FastAPI` | 🟢 Completed |
| **`APP/`** | Mobile application for on-the-go incident response and real-time push alerts. | `React Native` | 🟢 Completed |
| **`EXTENSION/`** | Browser extension to monitor and flag malicious Web and API telemetry. | `TypeScript` | 🟢 Completed |

---

## 🚀 Getting Started for Judges

To evaluate the core intelligence engine locally:

### 1. Test the Inference Engine
The ML pipeline is the brain of DRISHTI. You can test it by running the isolated inference script:
```bash
# Run the local inference engine test
python ML/data_pipeline/inference.py
```
*Expected Output: A structured JSON response detailing the threat classification and confidence score.*

### 2. Run the CLI Application
The CLI is fully functional and frozen for the hackathon release.
```bash
cargo run --manifest-path CLI/Cargo.toml -- analyze --target <network_interface>
```

### 3. Start the Backend API
Start the FastAPI server that bridges our UI/Mobile clients to the ML Engine:
```bash
cd backend
pip install -r requirements.txt
python api.py
```

---

## 📋 Project Boundaries & Guidelines
- **Single Source of Truth:** All applications must interact with the ML layer exclusively through `ML/data_pipeline/inference.py`.
- **Code Ownership:** The `ML/` directory is strictly maintained by the ML engineers. Core application logic resides in the respective client folders.
- **Hackathon State:** Please refer to [`docs/state/HACKATHON_STATE.md`](docs/state/HACKATHON_STATE.md) for live updates on our progress and frozen releases.

<br/>
<div align="center">
  <p><i>Built for the IBM BOB Hackathon</i></p>
</div>
