use drishti_domain::{
    ActionType, ExecutionMode, Incident, IncidentStage, ProgressionStatus, Recommendation,
    RiskScore, Severity, ThreatCategory, ThreatResult, TimelineNode,
};
use uuid::Uuid;

/// Correlates a batch of telemetry event threat results into a unified Incident model.
pub fn correlate_events(mut events: Vec<ThreatResult>) -> Incident {
    if events.is_empty() {
        return create_empty_incident();
    }

    // 1. Sort events chronologically by timestamp
    events.sort_by_key(|e| e.timestamp);

    // 2. Extract Primary Source Entity IP (Entity Correlation Heuristic v0.1)
    let src_ip = events
        .iter()
        .find_map(|e| e.context.src_ip.clone())
        .unwrap_or_else(|| "127.0.0.1".into());

    let correlation_heuristic =
        "Source Entity Correlation Heuristic v0.1 (src_ip grouping)".to_string();

    // 3. Construct Attack Progression Timeline & Validate Stages
    let mut timeline = Vec::new();
    let mut stage_sequence = Vec::new();

    for ev in &events {
        let stage = match ev.classification.category {
            ThreatCategory::Probe => IncidentStage::Reconnaissance,
            ThreatCategory::DoS => IncidentStage::Scanning,
            ThreatCategory::Exploitation | ThreatCategory::Botnet => {
                IncidentStage::ExploitationAttempt
            }
            ThreatCategory::Normal => IncidentStage::ContextEvent,
            ThreatCategory::Other | ThreatCategory::Unknown(_) => IncidentStage::Unspecified,
        };

        if stage != IncidentStage::ContextEvent && stage != IncidentStage::Unspecified {
            stage_sequence.push(stage);
        }

        timeline.push(TimelineNode {
            timestamp: ev.timestamp,
            stage,
            event_summary: format!(
                "Flow to port {} ({} bytes, {:.1}s)",
                ev.context.dst_port.unwrap_or(0),
                ev.context.src_bytes,
                ev.context.duration_sec
            ),
            threat_category: ev.classification.category.clone(),
            confidence: ev.confidence,
        });
    }

    // 4. Validate Progression Sequence (Strict Chronological Progression: Recon -> Scan -> Exploit)
    let is_valid_progression = validate_progression_sequence(&stage_sequence);

    let progression_status = if is_valid_progression {
        ProgressionStatus::Confirmed
    } else if !stage_sequence.is_empty() {
        ProgressionStatus::Unconfirmed
    } else {
        ProgressionStatus::None
    };

    // 5. Calculate Unified Incident Risk Score
    let max_single_risk = events
        .iter()
        .map(|e| e.risk_score.value)
        .fold(0.0f64, f64::max);

    let mut risk_factors = Vec::new();
    risk_factors.push(format!("Entity Correlation: Source IP {}", src_ip));
    risk_factors.push(format!(
        "Peak single-flow risk score ({:.1}/100)",
        max_single_risk
    ));

    let mut incident_risk_val = max_single_risk;

    if progression_status == ProgressionStatus::Confirmed {
        incident_risk_val += 15.0;
        risk_factors.push(format!(
            "Attack progression confirmed across {} valid sequence stages ({:?})",
            stage_sequence.len(),
            stage_sequence
        ));
    } else if progression_status == ProgressionStatus::Unconfirmed {
        risk_factors.push(format!(
            "Correlation present ({} flows), but attack progression sequence is unconfirmed",
            events.len()
        ));
    }

    let final_incident_risk = incident_risk_val.clamp(0.0, 100.0);

    let severity = match final_incident_risk {
        r if r >= 80.0 => Severity::Critical,
        r if r >= 65.0 => Severity::High,
        r if r >= 35.0 => Severity::Medium,
        _ => Severity::Low,
    };

    let incident_risk = RiskScore {
        value: (final_incident_risk * 10.0).round() / 10.0,
        level: severity.clone(),
    };

    // 6. Aggregate Evidence and Grounded Claims Across Events
    let mut evidence = Vec::new();
    let mut grounded_claims = Vec::new();

    for ev in &events {
        for item in &ev.evidence {
            if !evidence
                .iter()
                .any(|e: &drishti_domain::Evidence| e.id == item.id)
            {
                evidence.push(item.clone());
            }
        }
        for claim in &ev.grounded_claims {
            if !grounded_claims.contains(claim) {
                grounded_claims.push(claim.clone());
            }
        }
    }

    // 7. Grounded Incident Explanation
    let explanation = match progression_status {
        ProgressionStatus::Confirmed => format!(
            "Correlated {} telemetry flows from source host {}. Validated chronological attack progression sequence ({:?}). Overall incident risk index {:.1}/100 assigned.",
            events.len(), src_ip, stage_sequence, incident_risk.value
        ),
        ProgressionStatus::Unconfirmed => format!(
            "Correlated {} telemetry flows from source host {}. Flows occur in proximity, but attack progression sequence remains unconfirmed. Incident risk index {:.1}/100 assigned.",
            events.len(), src_ip, incident_risk.value
        ),
        ProgressionStatus::None => format!(
            "Correlated {} telemetry flows for host {}. All observed flows correspond to baseline baseline traffic.",
            events.len(), src_ip
        ),
    };

    // 8. Safety-Calibrated Unified Recommendation
    let max_confidence = events
        .iter()
        .map(|e| e.confidence.value())
        .fold(0.0f64, f64::max);

    let (action_type, summary, rationale) = if severity == Severity::High
        || severity == Severity::Critical
    {
        (
            ActionType::IsolateHost,
            format!("Isolate source host ({}) & block target ports.", src_ip),
            format!(
                "High-risk incident ({:.1}/100) confirmed. Host isolation recommended.",
                incident_risk.value
            ),
        )
    } else if severity == Severity::Medium {
        (
            ActionType::InspectPayload,
            format!("Inspect active traffic sessions from host {}.", src_ip),
            format!(
                "Moderate-risk incident ({:.1}/100). Containment is withheld because confidence ({:.1}%) is below the response threshold.",
                incident_risk.value, max_confidence * 100.0
            ),
        )
    } else {
        (
            ActionType::Monitor,
            format!("Monitor traffic logs for source host {}.", src_ip),
            format!(
                "Low-risk incident ({:.1}/100). Continuous telemetry monitoring advised.",
                incident_risk.value
            ),
        )
    };

    let recommendation = Recommendation {
        policy_id: "POL-INCIDENT-INITIAL".into(),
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

    let execution_mode = if events
        .iter()
        .any(|e| e.execution_mode == ExecutionMode::Production)
    {
        ExecutionMode::Production
    } else {
        ExecutionMode::MockSkeleton
    };

    // Calculate Unified Incident Confidence (Weighted average of flow confidences & progression validation)
    let avg_flow_conf =
        events.iter().map(|e| e.confidence.value()).sum::<f64>() / events.len() as f64;
    let incident_conf_val = if progression_status == ProgressionStatus::Confirmed {
        (avg_flow_conf * 1.15).min(1.0)
    } else {
        (avg_flow_conf * 0.85).max(0.0)
    };
    let incident_confidence = drishti_domain::Confidence::new(incident_conf_val);

    let temp_incident = Incident {
        id: Uuid::new_v4(),
        title: format!("Correlated Threat Incident — Host {}", src_ip),
        src_ip: Some(src_ip),
        correlation_heuristic,
        progression_status,
        timeline,
        events,
        incident_confidence,
        incident_risk,
        severity,
        risk_factors,
        evidence,
        explanation,
        grounded_claims,
        recommendation,
        audit_trail: drishti_domain::AuditTrail {
            incident_id: Uuid::nil(),
            policy_id: "POL-INITIAL".into(),
            evaluated_at: chrono::Utc::now(),
            eligible_actions: vec![],
            blocked_actions: vec![],
            selected_action: ActionType::Monitor,
            eligibility: drishti_domain::ActionEligibility::Ineligible,
            policy_rationale: "Initial policy evaluation".into(),
            human_decision: None,
        },
        human_decision: None,
        execution_mode,
    };

    temp_incident
}

fn validate_progression_sequence(stages: &[IncidentStage]) -> bool {
    if stages.len() < 2 {
        return false;
    }
    // Checks if sequence strictly follows non-decreasing progression order: Recon -> Scan -> Exploit
    for window in stages.windows(2) {
        let order1 = stage_order(window[0]);
        let order2 = stage_order(window[1]);
        if order1 > order2 {
            return false;
        }
    }
    true
}

fn stage_order(stage: IncidentStage) -> u8 {
    match stage {
        IncidentStage::Reconnaissance => 1,
        IncidentStage::Scanning => 2,
        IncidentStage::ExploitationAttempt => 3,
        IncidentStage::DataExfiltration => 4,
        IncidentStage::ContextEvent => 0,
        IncidentStage::Unspecified => 0,
    }
}

fn create_empty_incident() -> Incident {
    Incident {
        id: Uuid::new_v4(),
        title: "Empty Incident".into(),
        src_ip: None,
        correlation_heuristic: "Source Entity Correlation Heuristic v0.1".into(),
        progression_status: ProgressionStatus::None,
        timeline: vec![],
        events: vec![],
        incident_confidence: drishti_domain::Confidence::new(0.0),
        incident_risk: RiskScore {
            value: 0.0,
            level: Severity::Low,
        },
        severity: Severity::Low,
        risk_factors: vec![],
        evidence: vec![],
        explanation: "No telemetry events provided.".into(),
        grounded_claims: vec![],
        recommendation: Recommendation {
            policy_id: "POL-NONE".into(),
            action_type: ActionType::NoAction,
            eligibility: drishti_domain::ActionEligibility::Ineligible,
            summary: "No action required.".into(),
            rationale: "Empty telemetry payload.".into(),
            eligible_actions: vec![],
            blocked_actions: vec![],
            policy_vocabulary: vec![],
            is_automated_eligible: false,
        },
        audit_trail: drishti_domain::AuditTrail {
            incident_id: Uuid::nil(),
            policy_id: "POL-NONE".into(),
            evaluated_at: chrono::Utc::now(),
            eligible_actions: vec![],
            blocked_actions: vec![],
            selected_action: ActionType::NoAction,
            eligibility: drishti_domain::ActionEligibility::Ineligible,
            policy_rationale: "Empty telemetry payload.".into(),
            human_decision: None,
        },
        human_decision: None,
        execution_mode: ExecutionMode::MockSkeleton,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use drishti_domain::{Confidence, ThreatCategory, ThreatClassification, ThreatContext};

    #[test]
    fn test_progression_validation_logic() {
        let now = Utc::now();
        let mut ev_recon = ThreatResult {
            id: Uuid::new_v4(),
            timestamp: now,
            context: ThreatContext {
                protocol: "tcp".into(),
                src_ip: Some("192.168.1.105".into()),
                dst_ip: Some("10.0.0.1".into()),
                src_port: Some(1000),
                dst_port: Some(80),
                duration_sec: 1.0,
                src_bytes: 100,
                dst_bytes: 100,
                src_pkts: 1,
                dst_pkts: 1,
            },
            classification: ThreatClassification {
                category: ThreatCategory::Probe,
                family_name: None,
            },
            severity: Severity::Low,
            confidence: Confidence::new(0.60),
            risk_score: RiskScore {
                value: 30.0,
                level: Severity::Low,
            },
            risk_factors: vec![],
            evidence: vec![],
            explanation: "Probe event".into(),
            grounded_claims: vec![],
            recommendation: Recommendation {
                policy_id: "POL-1".into(),
                action_type: ActionType::Monitor,
                eligibility: drishti_domain::ActionEligibility::PermittedWaitingApproval,
                summary: "Monitor".into(),
                rationale: "Low risk".into(),
                eligible_actions: vec![ActionType::Monitor],
                blocked_actions: vec![],
                policy_vocabulary: vec![
                    ActionType::Monitor,
                    ActionType::InspectPayload,
                    ActionType::IsolateHost,
                ],
                is_automated_eligible: false,
            },
            human_decision: None,
            execution_mode: ExecutionMode::Production,
        };

        let mut ev_exploit = ThreatResult {
            id: Uuid::new_v4(),
            timestamp: now + chrono::Duration::seconds(10),
            context: ThreatContext {
                protocol: "udp".into(),
                src_ip: Some("192.168.1.105".into()),
                dst_ip: Some("10.0.0.1".into()),
                src_port: Some(1001),
                dst_port: Some(53),
                duration_sec: 150.0,
                src_bytes: 10500,
                dst_bytes: 500,
                src_pkts: 50,
                dst_pkts: 5,
            },
            classification: ThreatClassification {
                category: ThreatCategory::Exploitation,
                family_name: None,
            },
            severity: Severity::High,
            confidence: Confidence::new(0.85),
            risk_score: RiskScore {
                value: 75.0,
                level: Severity::High,
            },
            risk_factors: vec![],
            evidence: vec![],
            explanation: "Exploitation event".into(),
            grounded_claims: vec![],
            recommendation: Recommendation {
                policy_id: "POL-2".into(),
                action_type: ActionType::IsolateHost,
                eligibility: drishti_domain::ActionEligibility::PermittedWaitingApproval,
                summary: "Isolate".into(),
                rationale: "High risk".into(),
                eligible_actions: vec![ActionType::IsolateHost],
                blocked_actions: vec![],
                policy_vocabulary: vec![
                    ActionType::Monitor,
                    ActionType::InspectPayload,
                    ActionType::IsolateHost,
                ],
                is_automated_eligible: false,
            },
            human_decision: None,
            execution_mode: ExecutionMode::Production,
        };

        // Valid sequence: Recon (now) -> Exploit (now + 10s)
        let inc1 = correlate_events(vec![ev_recon.clone(), ev_exploit.clone()]);
        assert_eq!(inc1.progression_status, ProgressionStatus::Confirmed);

        // Out-of-order timestamps: Exploit (now + 10s) occurs FIRST, Recon (now + 20s) occurs SECOND
        ev_exploit.timestamp = now + chrono::Duration::seconds(10);
        ev_recon.timestamp = now + chrono::Duration::seconds(20);
        let inc2 = correlate_events(vec![ev_exploit, ev_recon]);
        assert_eq!(inc2.progression_status, ProgressionStatus::Unconfirmed);
    }
}
