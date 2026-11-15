use drishti_domain::{
    ActionType, Confidence, Recommendation, RiskScore, Severity, ThreatCategory,
    ThreatClassification, ThreatContext,
};

#[derive(Debug, Clone)]
pub struct RiskEvaluation {
    pub risk_score: RiskScore,
    pub severity: Severity,
    pub risk_factors: Vec<String>,
    pub recommendation: Recommendation,
}

/// Evaluates deterministic risk score, severity, risk factors, and safety-calibrated recommendation.
pub fn evaluate_risk_and_severity(
    classification: &ThreatClassification,
    confidence: Confidence,
    context: &ThreatContext,
    is_malicious: bool,
) -> RiskEvaluation {
    let mut risk_factors = Vec::new();

    // 1. Calculate Base Threat Weight from Category
    let base_weight = match &classification.category {
        ThreatCategory::Exploitation => 75.0,
        ThreatCategory::Botnet => 70.0,
        ThreatCategory::DoS => 65.0,
        ThreatCategory::Probe => 40.0,
        ThreatCategory::Other => 35.0,
        ThreatCategory::Normal => 5.0,
        ThreatCategory::Unknown(_) => 30.0,
    };

    if is_malicious {
        risk_factors.push(format!(
            "Base category '{:?}' weight ({:.0})",
            classification.category, base_weight
        ));
    }

    // 2. Scaled Signal = Base Weight * Confidence
    let mut calculated_score = base_weight * confidence.value();

    // 3. Telemetry Anomaly Adjustments
    let epsilon = 1e-6;
    let byte_ratio = context.src_bytes as f64 / (context.dst_bytes as f64 + epsilon);
    let duration = context.duration_sec;

    if is_malicious {
        if byte_ratio > 10.0 {
            calculated_score += 15.0;
            risk_factors.push(format!(
                "Asymmetric outbound byte ratio ({:.1}:1)",
                byte_ratio
            ));
        }

        if context.src_bytes > 5000 {
            calculated_score += 10.0;
            risk_factors.push(format!(
                "Elevated source payload volume ({} bytes)",
                context.src_bytes
            ));
        }

        if duration > 60.0 {
            calculated_score += 10.0;
            risk_factors.push(format!("Prolonged connection duration ({:.1}s)", duration));
        }
    }

    // 4. Uncertainty Penalty
    if is_malicious && confidence.value() < 0.50 {
        calculated_score -= 10.0;
        risk_factors.push(format!(
            "Uncertainty penalty applied (Confidence {:.1}% < 50%)",
            confidence.value() * 100.0
        ));
    }

    // 5. Hard Bounds & Normal Traffic Calibration
    let final_risk_val = if !is_malicious || classification.category == ThreatCategory::Normal {
        (calculated_score).clamp(0.0, 25.0)
    } else {
        calculated_score.clamp(15.0, 100.0)
    };

    // 6. Map Numerical Risk to Severity
    let severity = match final_risk_val {
        r if r >= 80.0 => Severity::Critical,
        r if r >= 65.0 => Severity::High,
        r if r >= 35.0 => Severity::Medium,
        _ => Severity::Low,
    };

    let risk_score = RiskScore {
        value: (final_risk_val * 10.0).round() / 10.0,
        level: severity.clone(),
    };

    // 7. Safety-Calibrated Defensive Recommendation Matrix
    let (action_type, summary, rationale) = if !is_malicious
        || severity == Severity::Low
        || confidence.value() < 0.40
    {
        (
            ActionType::Monitor,
            "Observe source IP behavior & record telemetry logs.".to_string(),
            format!(
                "Low-risk event ({:.1}/100) or low model confidence ({:.1}%). Containment is withheld to avoid false positives.",
                risk_score.value, confidence.value() * 100.0
            ),
        )
    } else if confidence.value() < 0.70 || severity == Severity::Medium {
        (
            ActionType::InspectPayload,
            "Investigate host behavior & inspect active payload traffic.".to_string(),
            format!(
                "Moderate-risk event ({:?}, Risk {:.1}/100). Containment is withheld because confidence ({:.1}%) is below the response threshold.",
                classification.category, risk_score.value, confidence.value() * 100.0
            ),
        )
    } else {
        (
            ActionType::IsolateHost,
            format!(
                "Isolate target host endpoint ({}) & block suspicious port.",
                context.src_ip.as_deref().unwrap_or("source host")
            ),
            format!(
                "High threat confidence ({:.1}%) and severe risk index ({:.1}/100) confirmed.",
                confidence.value() * 100.0,
                risk_score.value
            ),
        )
    };

    let recommendation = Recommendation {
        policy_id: "POL-SINGLE-EVENT-v1.0".into(),
        action_type: action_type.clone(),
        eligibility: drishti_domain::ActionEligibility::PermittedWaitingApproval,
        summary,
        rationale,
        eligible_actions: vec![action_type],
        blocked_actions: vec![],
        policy_vocabulary: vec![
            ActionType::Monitor,
            ActionType::InspectPayload,
            ActionType::IsolateHost,
        ],
        is_automated_eligible: false,
    };

    RiskEvaluation {
        risk_score,
        severity,
        risk_factors,
        recommendation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_risk_decoupled_from_confidence() {
        let classification = ThreatClassification {
            category: ThreatCategory::Exploitation,
            family_name: None,
        };
        let confidence = Confidence::new(0.36); // Low model confidence
        let context = ThreatContext {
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

        let eval = evaluate_risk_and_severity(&classification, confidence, &context, true);

        // Assert confidence (0.36) != risk score (not equal to 36.0)
        assert_ne!(eval.risk_score.value, 36.0);
        // Low confidence must trigger Monitor / InspectPayload, NEVER aggressive isolation
        assert_ne!(eval.recommendation.action_type, ActionType::IsolateHost);
    }

    #[test]
    fn test_benign_traffic_risk() {
        let classification = ThreatClassification {
            category: ThreatCategory::Normal,
            family_name: None,
        };
        let confidence = Confidence::new(0.99);
        let context = ThreatContext {
            protocol: "tcp".into(),
            src_ip: Some("192.168.1.5".into()),
            dst_ip: Some("10.0.0.1".into()),
            src_port: Some(443),
            dst_port: Some(80),
            duration_sec: 0.05,
            src_bytes: 200,
            dst_bytes: 800,
            src_pkts: 2,
            dst_pkts: 4,
        };

        let eval = evaluate_risk_and_severity(&classification, confidence, &context, false);
        assert_eq!(eval.severity, Severity::Low);
        assert_eq!(eval.recommendation.action_type, ActionType::Monitor);
    }
}
