use drishti_domain::{
    Confidence, Evidence, EvidenceDirection, EvidenceSource, GroundedClaim, ThreatClassification,
    ThreatContext,
};

pub struct ExplanationPackage {
    pub evidence: Vec<Evidence>,
    pub explanation: String,
    pub grounded_claims: Vec<GroundedClaim>,
}

/// Hardens evidence into structured structs and generates grounded explanation claims with provenance tracking.
pub fn build_grounded_explanation_and_evidence(
    context: &ThreatContext,
    mut model_evidence: Vec<Evidence>,
    classification: &ThreatClassification,
    confidence: Confidence,
    risk_val: f64,
    is_malicious: bool,
) -> ExplanationPackage {
    let mut all_evidence = Vec::new();
    let mut ev_id_counter = 1;

    // 1. Re-index model evidence with canonical IDs
    for mut ev in model_evidence.drain(..) {
        ev.id = format!("EV-{:03}", ev_id_counter);
        ev_id_counter += 1;
        all_evidence.push(ev);
    }

    // 2. Add Observable Telemetry Context Evidence
    let epsilon = 1e-6;
    let byte_ratio = context.src_bytes as f64 / (context.dst_bytes as f64 + epsilon);

    if byte_ratio > 10.0 {
        all_evidence.push(Evidence {
            id: format!("EV-{:03}", ev_id_counter),
            feature_name: "byte_ratio".into(),
            observed_value: format!("{:.1}:1", byte_ratio),
            importance_weight: 0.40,
            direction: EvidenceDirection::IncreasedRisk,
            source: EvidenceSource::TelemetryContext,
        });
        ev_id_counter += 1;
    }

    if context.src_bytes > 5000 {
        all_evidence.push(Evidence {
            id: format!("EV-{:03}", ev_id_counter),
            feature_name: "src_bytes".into(),
            observed_value: context.src_bytes.to_string(),
            importance_weight: 0.35,
            direction: EvidenceDirection::IncreasedRisk,
            source: EvidenceSource::TelemetryContext,
        });
        ev_id_counter += 1;
    }

    if context.duration_sec > 60.0 {
        all_evidence.push(Evidence {
            id: format!("EV-{:03}", ev_id_counter),
            feature_name: "duration_sec".into(),
            observed_value: format!("{:.1}s", context.duration_sec),
            importance_weight: 0.30,
            direction: EvidenceDirection::IncreasedRisk,
            source: EvidenceSource::TelemetryContext,
        });
        // ev_id_counter += 1;
    }

    // 3. Construct Grounded Claims with Evidence Cross-References
    let mut grounded_claims = Vec::new();

    if is_malicious {
        let telemetry_ev_ids: Vec<String> = all_evidence
            .iter()
            .filter(|e| e.source == EvidenceSource::TelemetryContext)
            .map(|e| e.id.clone())
            .collect();

        let model_ev_ids: Vec<String> = all_evidence
            .iter()
            .filter(|e| e.source == EvidenceSource::ModelAttribution)
            .map(|e| e.id.clone())
            .collect();

        grounded_claims.push(GroundedClaim {
            claim_text: format!(
                "[KNOWN] SOTA ensemble model classified traffic as '{:?}' with {:.1}% statistical confidence.",
                classification.category,
                confidence.value() * 100.0
            ),
            supporting_evidence_ids: model_ev_ids,
        });

        if !telemetry_ev_ids.is_empty() {
            grounded_claims.push(GroundedClaim {
                claim_text: format!(
                    "[INFERRED] Traffic exhibited elevated source payload volume ({:?}) and asymmetric flow duration.",
                    context.src_bytes
                ),
                supporting_evidence_ids: telemetry_ev_ids,
            });
        }

        if confidence.value() < 0.50 {
            grounded_claims.push(GroundedClaim {
                claim_text: format!(
                    "[UNCERTAIN] Model confidence ({:.1}%) is below response threshold (50%). Host containment withheld.",
                    confidence.value() * 100.0
                ),
                supporting_evidence_ids: vec![],
            });
        }
    } else {
        grounded_claims.push(GroundedClaim {
            claim_text: format!(
                "[KNOWN] Telemetry flow is classified as Normal by SOTA ensemble model ({:.1}% confidence).",
                confidence.value() * 100.0
            ),
            supporting_evidence_ids: vec![],
        });
    }

    // 4. Synthesize Grounded Narrative Summary
    let explanation = if is_malicious {
        format!(
            "Observed traffic matched model classification '{:?}' ({:.1}% confidence). Risk index {:.1}/100 assigned based on source payload imbalance ({}:1 byte ratio) and prolonged connection duration ({:.1}s).",
            classification.category,
            confidence.value() * 100.0,
            risk_val,
            byte_ratio.round() as u64,
            context.duration_sec
        )
    } else {
        "Observed network flow parameters match benign baseline traffic standards.".to_string()
    };

    ExplanationPackage {
        evidence: all_evidence,
        explanation,
        grounded_claims,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use drishti_domain::{Confidence, ThreatCategory, ThreatClassification, ThreatContext};

    #[test]
    fn test_grounded_claim_evidence_linking() {
        let ctx = ThreatContext {
            protocol: "udp".into(),
            src_ip: Some("192.168.1.1".into()),
            dst_ip: Some("10.0.0.1".into()),
            src_port: Some(1000),
            dst_port: Some(53),
            duration_sec: 150.0,
            src_bytes: 10500,
            dst_bytes: 500,
            src_pkts: 50,
            dst_pkts: 5,
        };

        let classification = ThreatClassification {
            category: ThreatCategory::Other,
            family_name: None,
        };

        let pkg = build_grounded_explanation_and_evidence(
            &ctx,
            vec![],
            &classification,
            Confidence::new(0.36),
            37.6,
            true,
        );
        assert!(!pkg.evidence.is_empty());
        assert!(!pkg.grounded_claims.is_empty());
        assert!(pkg
            .grounded_claims
            .iter()
            .any(|c| c.claim_text.contains("[UNCERTAIN]")));
    }
}
