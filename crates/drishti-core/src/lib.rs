use chrono::Utc;
use drishti_correlate::correlate_events;
use drishti_domain::{Incident, ThreatResult};
use drishti_evidence::build_grounded_explanation_and_evidence;
use drishti_inference::{InferenceEngine, InferenceError};
use drishti_ingest::{load_telemetry_batch, load_telemetry_file, IngestError};
use drishti_risk::evaluate_risk_and_severity;
use std::path::Path;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Ingest error: {0}")]
    IngestFailed(#[from] IngestError),
    #[error("Inference error: {0}")]
    InferenceFailed(#[from] InferenceError),
}

/// Orchestrates single-event telemetry analysis following the Golden Path.
pub fn analyze_file<P: AsRef<Path>>(
    path: P,
    engine: &dyn InferenceEngine,
) -> Result<ThreatResult, CoreError> {
    let context = load_telemetry_file(path)?;
    analyze_context(&context, engine)
}

/// Orchestrates multi-event telemetry batch analysis into a correlated Incident.
pub fn analyze_incident_file<P: AsRef<Path>>(
    path: P,
    engine: &dyn InferenceEngine,
) -> Result<Incident, CoreError> {
    let batch = load_telemetry_batch(path)?;
    let mut results = Vec::new();

    for ctx in batch {
        let res = analyze_context(&ctx, engine)?;
        results.push(res);
    }

    let mut incident = correlate_events(results);
    let policy_res = drishti_recommend::evaluate_defensive_policy(&incident);
    incident.recommendation = policy_res.recommendation;
    incident.audit_trail = policy_res.audit_trail;

    Ok(incident)
}

fn analyze_context(
    context: &drishti_domain::ThreatContext,
    engine: &dyn InferenceEngine,
) -> Result<ThreatResult, CoreError> {
    let inference_output = engine.predict(context)?;

    let risk_eval = evaluate_risk_and_severity(
        &inference_output.classification,
        inference_output.confidence,
        context,
        inference_output.is_malicious,
    );

    let explanation_pkg = build_grounded_explanation_and_evidence(
        context,
        inference_output.evidence,
        &inference_output.classification,
        inference_output.confidence,
        risk_eval.risk_score.value,
        inference_output.is_malicious,
    );

    let result = ThreatResult {
        id: Uuid::new_v4(),
        timestamp: Utc::now(),
        context: context.clone(),
        classification: inference_output.classification,
        severity: risk_eval.severity,
        confidence: inference_output.confidence,
        risk_score: risk_eval.risk_score,
        risk_factors: risk_eval.risk_factors,
        evidence: explanation_pkg.evidence,
        explanation: explanation_pkg.explanation,
        grounded_claims: explanation_pkg.grounded_claims,
        recommendation: risk_eval.recommendation,
        human_decision: None,
        execution_mode: inference_output.execution_mode,
    };

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use drishti_inference::{MockInferenceEngine, UnconfiguredProductionInferenceEngine};
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_production_engine_fails_in_ch0() {
        let mut tmp_file = NamedTempFile::new().unwrap();
        writeln!(
            tmp_file,
            r#"{{
            "protocol": "tcp",
            "src_bytes": 100,
            "dst_bytes": 100,
            "src_pkts": 1,
            "dst_pkts": 1,
            "duration_sec": 0.5
        }}"#
        )
        .unwrap();

        let engine = UnconfiguredProductionInferenceEngine;
        let res = analyze_file(tmp_file.path(), &engine);
        assert!(matches!(
            res,
            Err(CoreError::InferenceFailed(
                InferenceError::EngineNotConfigured(_)
            ))
        ));
    }

    #[test]
    fn test_mock_engine_analyzes_fixture_file() {
        let mut tmp_file = NamedTempFile::new().unwrap();
        writeln!(
            tmp_file,
            r#"{{
            "protocol": "udp",
            "src_bytes": 10500,
            "dst_bytes": 500,
            "src_pkts": 50,
            "dst_pkts": 5,
            "duration_sec": 150.0
        }}"#
        )
        .unwrap();

        let engine = MockInferenceEngine;
        let result = analyze_file(tmp_file.path(), &engine).expect("Analysis failed");
        assert!(result.risk_score.value > 50.0);
        assert_eq!(
            result.execution_mode,
            drishti_domain::ExecutionMode::MockSkeleton
        );
    }
}
