# DRISHTI — Antigravity Project Context Handover
## Purpose: Understand the project before beginning ML work

> **This document is intentionally limited to project context, product intent, PS-6 requirements, architecture boundaries, and expected outcomes.**
> It does **not** prescribe datasets, preprocessing, model-training methods, evaluation methodology, hyperparameters, or implementation steps. Those decisions will be provided separately in the exact Antigravity execution prompt.

---

# 1. PROJECT IDENTITY

## Hackathon
**IBM BOB National Hackathon**

## Selected Problem Statement
**PS-6 — AI-Powered Cyber Threat Detection & Response**

## Product Name
**DRISHTI**

## Full Form
**Dynamic Risk Intelligence for Security Threat Identification**

## Current stage
The team has completed the initial problem-selection and product-concept stages and is now moving into the technical intelligence/model layer of the solution.

The current task is to establish the ML intelligence capability that will eventually feed the rest of the DRISHTI product.

---

# 2. PROBLEM WE ARE SOLVING

The selected problem is centered on using AI/ML to analyze security/network data and turn it into useful cyber-threat intelligence.

The intended solution must move beyond simply identifying whether traffic is suspicious. It should support a complete security decision workflow:

**Detect → Classify → Assess Risk → Explain → Recommend Response → Human Decision → Visualize**

The technical system should help transform raw or low-level security telemetry into information that a human operator can understand and act upon.

The model is therefore not the product by itself. It is one intelligence component inside a larger decision-support system.

---

# 3. REQUIRED PRODUCT OUTCOMES FROM PS-6

The final DRISHTI solution must support the following outcomes:

## 3.1 Detection
Identify whether observed activity is benign or suspicious/malicious.

## 3.2 Classification
Where the available evidence supports it, identify the category/family/type of threat.

## 3.3 Severity / Risk
Convert technical threat signals into an understandable level of risk or severity.

## 3.4 Explanation
Explain why the system considers the activity suspicious and what evidence contributed to the decision.

## 3.5 Recommended Response
Translate the detected threat into a practical recommended action for the operator.

## 3.6 Visualization
Present the threat, context, evidence, risk and recommendation in a form that is understandable to the intended user.

The ML subsystem is expected to provide reliable predictive signals that allow these downstream outcomes to be produced.

---

# 4. OUR PRODUCT THESIS

DRISHTI is intended to be a:

> **Lightweight, sovereign-capable, composable security intelligence layer that turns security telemetry into contextualized and actionable threat decisions.**

The product is intentionally not positioned as a direct replacement for every enterprise security platform.

The broader thesis is that advanced security intelligence should be easier to consume, integrate and embed into existing security workflows.

---

# 5. WHAT MAKES DRISHTI DIFFERENT

The team has studied the direction of major security platforms and does not want to reproduce a generic SIEM/XDR/SOC product.

The intended differentiation is centered on the **intelligence layer and how it is consumed**.

DRISHTI is intended to:

- work with existing security workflows rather than requiring a complete replacement;
- make security intelligence portable and composable;
- provide both a CLI and a visual web interface;
- expose an API/integration/extension direction for future embedding;
- keep the system lightweight relative to heavyweight enterprise security platforms;
- preserve human control over meaningful security actions;
- make technical security signals understandable and actionable rather than simply generating more alerts.

The core product idea is therefore not merely:

> “detect an attack.”

It is:

> **turn security signals into an explainable decision that a person or another system can use.**

---

# 6. TARGET USERS

The initial product is intended to be useful across:

- startups;
- small and growing technical organizations;
- development/DevOps teams;
- infrastructure operators;
- security operators and analysts;
- organizations that have security data but do not want to replace their entire existing security stack.

The broader architecture should remain capable of expanding toward larger environments later.

The first implementation should remain focused enough to be completed and demonstrated within the hackathon timeframe.

---

# 7. THE INITIAL PRODUCT WEDGE

The initial implementation is intentionally focused on **network-flow/security telemetry intelligence**.

The first practical chain is:

**Network/security telemetry**
→ **Threat Detection**
→ **Threat Classification**
→ **Risk/Severity**
→ **Evidence & Explanation**
→ **Recommended Response**
→ **Human Decision**
→ **Visualization**

This narrow implementation is deliberate.

The team does NOT want to build endpoint, cloud, IoT, identity, compliance, vulnerability management, full SIEM, and full autonomous SOC functionality during the first hackathon MVP.

Those are possible future extensions, not current implementation scope.

---

# 8. INTENDED SYSTEM RESPONSIBILITY SPLIT

DRISHTI is deliberately designed as a layered intelligence system rather than an “LLM does everything” system.

## ML / Predictive Intelligence Layer
Responsible for predictive signals such as:

- detection;
- classification;
- anomaly/behavior signals where appropriate;
- confidence/probability or equivalent model output;
- other measurable predictive signals.

## Deterministic Logic Layer
Responsible for things that should remain controlled, explicit and reproducible, such as:

- risk/severity mapping;
- thresholding;
- correlation logic;
- policy constraints;
- safety conditions;
- response control.

## AI / Reasoning Layer
Responsible for tasks such as:

- converting structured evidence into understandable explanations;
- contextual summaries;
- investigation assistance;
- response recommendation language;
- potentially richer reasoning workflows later.

The generative AI layer should not fabricate technical evidence. Explanations and recommendations must ultimately be grounded in actual system evidence.

---

# 9. INTENDED HIGH-LEVEL PRODUCT FLOW

The high-level concept is:

```text
Security Telemetry
        ↓
Intelligence Layer
        ↓
Threat Detection
        ↓
Threat Classification
        ↓
Risk / Severity
        ↓
Evidence + Context
        ↓
Explanation
        ↓
Recommended Response
        ↓
Human Decision
        ↓
CLI / UI / API / Integration
```

This is the conceptual product flow.

The exact technical implementation is intentionally left to the technical work that follows.

---

# 10. MODEL'S ROLE INSIDE THE PRODUCT

The model is not expected to solve every part of the security problem.

Its purpose is to produce **trustworthy predictive intelligence** that the rest of DRISHTI can consume.

The model layer should ultimately expose enough structured information for downstream components to answer:

### What happened?
Threat/prediction.

### What type is it?
Classification where supported.

### How strongly does the model believe this?
Confidence/probability or equivalent signal.

### Why was it flagged?
Evidence that can be connected to actual input/model behavior.

### What should happen next?
The downstream risk/recommendation system can use the predictive signals and context to produce a controlled recommendation.

---

# 11. EXPECTED ML OUTPUT CONTRACT

The technical training work should ultimately produce a model/interface that can provide structured outputs conceptually similar to:

```text
Prediction
Threat / class
Confidence or probability
Relevant evidence/signals
Model/version metadata
```

The exact schema is not fixed by this document.

The important requirement is that the output is structured and usable by the rest of the system rather than being an isolated notebook result.

---

# 12. TRUST IS A CORE PRODUCT REQUIREMENT

Cybersecurity decisions require more than a high headline accuracy number.

DRISHTI is intended to help a human understand and make a decision, so the product must ultimately support:

- understandable evidence;
- transparent confidence/signals;
- controlled response recommendations;
- human approval for consequential actions;
- clear failure behavior;
- honest representation of uncertainty.

The team does not want to claim capabilities that have not been demonstrated.

Examples of claims we should avoid unless actually supported:

- perfect detection;
- universal attack coverage;
- guaranteed zero-day detection;
- production-grade accuracy based only on benchmark results;
- autonomous response without safeguards.

---

# 13. LIGHTWEIGHT + SOVEREIGN DIRECTION

A core product principle is that security telemetry should not need to leave the user's environment unnecessarily.

The architecture should therefore remain compatible with a lightweight/local/sovereign deployment model where practical.

This is a trust and deployment principle, not the sole USP.

The primary value proposition remains:

> **turn difficult security telemetry into understandable, prioritized and actionable intelligence.**

---

# 14. DUAL-MODE PRODUCT EXPERIENCE

DRISHTI is intentionally planned as a dual-mode product.

## CLI
The CLI represents the developer/operator/automation interface.

Conceptually, users should eventually be able to perform intelligence operations from the terminal and integrate the output into scripts or workflows.

Examples of future conceptual capabilities include:

```text
analyze telemetry
inspect an incident
explain a detection
retrieve threat context
obtain a recommendation
export structured results
```

These are product-direction examples, not fixed command names.

## Web UI
The UI is intended for:

- visual investigation;
- understanding the threat;
- seeing risk/context;
- reviewing evidence;
- understanding recommendations;
- demonstration to judges/users.

The UI should complement the intelligence engine rather than duplicate it.

---

# 15. COMPOSABLE / EXTENSION DIRECTION

A major long-term design principle is that DRISHTI should be capable of sitting as a layer over existing systems.

Conceptually:

```text
Existing telemetry / security system
                ↓
        DRISHTI Intelligence
                ↓
      Detection / Context / Risk
                ↓
       Explanation / Recommendation
                ↓
      Existing workflow / CLI / UI / API
```

Future adapters could potentially extend the same intelligence layer to:

- endpoint telemetry;
- cloud telemetry;
- IoT telemetry;
- logs;
- other security event sources.

These future domains are **not part of the first MVP**.

---

# 16. PRODUCT PRINCIPLES

The team has explicitly chosen these principles:

### 1. Narrow implementation, broad future
Solve one clearly defined security workflow extremely well before expanding.

### 2. Intelligence over infrastructure
Focus on the intelligence/decision layer instead of recreating every enterprise security subsystem.

### 3. AI where AI adds value
Do not use an LLM for tasks that deterministic logic or conventional ML handles more reliably.

### 4. Explainability over black-box claims
The system should make it possible to understand the reason for a result.

### 5. Human-controlled security actions
AI can detect, reason and recommend; consequential actions remain controlled.

### 6. Composability
Design the intelligence so it can eventually be consumed by different interfaces and systems.

### 7. Evidence over marketing
Every performance or business claim must be supported by evidence.

### 8. Demoability
The technical system must ultimately support a clear and repeatable live demonstration.

---

# 17. WHAT SUCCESS LOOKS LIKE FOR THE ML LAYER

The model-training work is successful when it produces a **credible intelligence component** that can later support the DRISHTI product flow.

At the product level, we need to be able to demonstrate that DRISHTI can move from security telemetry toward:

**Detection**
→ **Classification**
→ **Risk signal**
→ **Grounded explanation**
→ **Actionable recommendation**

The ML component must therefore be suitable for integration into the product rather than being a disconnected research experiment.

---

# 18. EXPECTED FINAL TECHNICAL OUTCOMES

After the technical intelligence/model work is complete, the broader project should have the following categories of outcomes available:

## Predictive outcome
A working threat detection capability.

## Classification outcome
A working attack-category/family prediction capability where supported by the underlying evidence.

## Confidence outcome
A structured model confidence/probability signal or equivalent output.

## Evidence outcome
A trustworthy connection between the prediction and the underlying input/features/signals.

## Integration outcome
A clean interface through which the rest of DRISHTI can consume model predictions.

## Product outcome
The predictive outputs can participate in the larger:

**Detect → Classify → Score → Explain → Recommend → Human Decision**

workflow.

---

# 19. CURRENT DEVELOPMENT BOUNDARY

At the moment, Antigravity is being handed the project context before the ML implementation begins.

### Antigravity should understand:

- what DRISHTI is;
- what PS-6 requires;
- what users we are designing for;
- what the product is trying to achieve;
- why the product is different;
- what the ML layer is responsible for;
- what the downstream system needs from the ML layer;
- what is in the current scope;
- what is explicitly outside the current scope.

### Antigravity should NOT infer from this document:

- a fixed dataset;
- a fixed model family;
- a fixed preprocessing pipeline;
- a fixed train/test strategy;
- a fixed feature-selection method;
- a fixed evaluation protocol;
- a fixed hyperparameter configuration;
- a fixed deployment technology.

Those decisions will be supplied and evaluated separately.

---

# 20. TEAM'S ENGINEERING PHILOSOPHY

This is a one-day hackathon environment.

The team values:

**working end-to-end capability > feature count**

**evidence > impressive claims**

**reliability > unnecessary sophistication**

**clear architecture > excessive infrastructure**

**measurable outcomes > vague AI claims**

**demo reliability > cosmetic complexity**

The team does not want a technically complicated system that cannot be explained, validated or demonstrated within the available time.

---

# 21. HUMAN DECISION AUTHORITY

Humans retain final authority over:

- product direction;
- scope;
- model-selection trade-offs;
- architecture changes;
- claims made in the presentation;
- major destructive changes;
- final demo state;
- final submission.

Antigravity should challenge weak assumptions rather than blindly executing them, but should not silently change product direction.

---

# 22. SHARED WORKSPACE CONTEXT

DRISHTI is being developed using a shared Git repository that may be opened by:

- human team members;
- IBM Bob;
- Google Antigravity.

Both agents can work on the same repository, but shared visibility does not mean unrestricted shared ownership.

The project uses shared state/coordination artifacts such as:

- `HACKATHON_STATE.md`
- `TASK_BOARD.md`
- `ACTIVE_WORK.md`
- `FILE_OWNERSHIP.md`
- `DECISIONS.md`

Any implementation work should respect the repository's existing coordination rules.

---

# 23. IMPORTANT PRODUCT LANGUAGE

Preferred language:

- security intelligence;
- threat detection;
- threat classification;
- contextualized threat;
- risk;
- evidence;
- explainable decision;
- recommended response;
- human-controlled action;
- composable intelligence;
- lightweight;
- sovereign-capable;
- integration layer.

Avoid positioning DRISHTI as:

- a complete replacement for every enterprise security platform;
- an omniscient AI SOC;
- a guaranteed zero-day detector;
- an autonomous destructive response system;
- “just another dashboard.”

---

# 24. THE SINGLE MOST IMPORTANT PRODUCT IDEA

The team is not trying to prove that an ML model can classify rows in a cybersecurity dataset.

The team is trying to build a product where:

> **low-level security signals become understandable, prioritized and actionable decisions.**

The model is an important part of that transformation, but the product value comes from the complete intelligence chain.

---

# 25. HANDOVER COMPLETE

Antigravity should now understand the project at the product and problem level.

The next instructions will separately define the technical work required for the ML/data stage.

**Do not infer the training methodology from this document.**

Use this document as the authoritative product-context handover for the current stage.
