use drishti_domain::{ExecutionMode, Incident, ThreatResult};

pub enum OutputFormat {
    PrettyTable,
    Json,
}

pub fn render_threat_result(result: &ThreatResult, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(result)
            .unwrap_or_else(|_| "{\"error\": \"JSON serialization failed\"}".into()),
        OutputFormat::PrettyTable => render_pretty_table(result),
    }
}

pub fn render_incident(incident: &Incident, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(incident)
            .unwrap_or_else(|_| "{\"error\": \"JSON serialization failed\"}".into()),
        OutputFormat::PrettyTable => render_incident_pretty(incident),
    }
}

fn render_pretty_table(result: &ThreatResult) -> String {
    let mode_str = match result.execution_mode {
        ExecutionMode::Production => "[PRODUCTION - LIVE MODEL]",
        ExecutionMode::MockSkeleton => "[MOCK / UNINTEGRATED ML]",
    };

    let mut out = String::new();
    out.push_str("====================================================\n");
    out.push_str("      DRISHTI SECURITY THREAT INTELLIGENCE         \n");
    out.push_str("====================================================\n");
    out.push_str(&format!("Execution Status: {}\n", mode_str));
    out.push_str(&format!("Decision ID     : {}\n", result.id));
    out.push_str(&format!(
        "Timestamp       : {}\n",
        result.timestamp.to_rfc3339()
    ));
    out.push_str("----------------------------------------------------\n");
    out.push_str("TELEMETRY CONTEXT:\n");
    out.push_str(&format!(
        "  Protocol      : {}\n",
        result.context.protocol.to_uppercase()
    ));
    out.push_str(&format!(
        "  Endpoints     : {} -> {}\n",
        result.context.src_ip.as_deref().unwrap_or("N/A"),
        result.context.dst_ip.as_deref().unwrap_or("N/A")
    ));
    out.push_str(&format!(
        "  Bytes (Src/Dst): {} / {}\n",
        result.context.src_bytes, result.context.dst_bytes
    ));
    out.push_str(&format!(
        "  Duration      : {:.2}s\n",
        result.context.duration_sec
    ));
    out.push_str("----------------------------------------------------\n");
    out.push_str("THREAT ASSESSMENT:\n");
    out.push_str(&format!(
        "  Classification: {:?}\n",
        result.classification.category
    ));
    if let Some(family) = &result.classification.family_name {
        out.push_str(&format!("  Family Name   : {}\n", family));
    }
    out.push_str(&format!(
        "  Model Conf.   : {:.2}%\n",
        result.confidence.value() * 100.0
    ));
    out.push_str(&format!(
        "  Risk Score    : {:.1} / 100\n",
        result.risk_score.value
    ));
    out.push_str(&format!("  Severity      : {:?}\n", result.severity));
    out.push_str("----------------------------------------------------\n");
    out.push_str("TRACEABLE RISK FACTORS:\n");
    if result.risk_factors.is_empty() {
        out.push_str("  (None - baseline traffic)\n");
    } else {
        for factor in &result.risk_factors {
            out.push_str(&format!("  * {}\n", factor));
        }
    }
    out.push_str("----------------------------------------------------\n");
    out.push_str("STRUCTURED OBSERVABLE EVIDENCE:\n");
    if result.evidence.is_empty() {
        out.push_str("  (None flagged)\n");
    } else {
        for ev in &result.evidence {
            out.push_str(&format!(
                "  [{}] Feature: {} = {} | Weight: {:.2} | Dir: {:?} | Src: {:?}\n",
                ev.id,
                ev.feature_name,
                ev.observed_value,
                ev.importance_weight,
                ev.direction,
                ev.source
            ));
        }
    }
    out.push_str("----------------------------------------------------\n");
    out.push_str("GROUNDED CLAIMS & EXPLANATION:\n");
    for claim in &result.grounded_claims {
        let refs = if claim.supporting_evidence_ids.is_empty() {
            "".to_string()
        } else {
            format!(" [Ref: {}]", claim.supporting_evidence_ids.join(", "))
        };
        out.push_str(&format!("  * {}{}\n", claim.claim_text, refs));
    }
    out.push_str("----------------------------------------------------\n");
    out.push_str("RECOMMENDED RESPONSE:\n");
    out.push_str(&format!(
        "  Action Type   : {:?}\n",
        result.recommendation.action_type
    ));
    out.push_str(&format!(
        "  Action Summary: {}\n",
        result.recommendation.summary
    ));
    out.push_str(&format!(
        "  Rationale     : {}\n",
        result.recommendation.rationale
    ));
    out.push_str("----------------------------------------------------\n");
    out.push_str("HUMAN DECISION AUTHORITY:\n");
    out.push_str("  Status        : Human approval required before executing response.\n");
    out.push_str("====================================================\n");

    out
}

fn render_incident_pretty(incident: &Incident) -> String {
    let mode_str = match incident.execution_mode {
        ExecutionMode::Production => "[PRODUCTION - LIVE MODEL]",
        ExecutionMode::MockSkeleton => "[MOCK / UNINTEGRATED ML]",
    };

    let progression_str = match incident.progression_status {
        drishti_domain::ProgressionStatus::Confirmed => "CONFIRMED",
        drishti_domain::ProgressionStatus::Unconfirmed
        | drishti_domain::ProgressionStatus::None => {
            "UNCONFIRMED (Model evidence insufficient for attack chain)"
        }
    };

    let severity_str = match incident.severity {
        drishti_domain::Severity::Critical => "CRITICAL",
        drishti_domain::Severity::High => "HIGH",
        drishti_domain::Severity::Medium => "MEDIUM",
        drishti_domain::Severity::Low => "LOW",
    };

    let eligible_str = incident
        .recommendation
        .eligible_actions
        .iter()
        .map(|a| format!("{:?}", a))
        .collect::<Vec<_>>()
        .join(", ");

    let vocab_str = incident
        .recommendation
        .policy_vocabulary
        .iter()
        .map(|a| format!("{:?}", a))
        .collect::<Vec<_>>()
        .join(", ");

    let mut out = String::new();
    out.push_str("╭────────────────────────────────────────────────────────╮\n");
    out.push_str("│         DRISHTI CORRELATED SECURITY INCIDENT           │\n");
    out.push_str("╰────────────────────────────────────────────────────────╯\n");
    out.push_str(&format!("Execution Status: {}\n", mode_str));
    out.push_str(&format!("Incident Title  : {}\n", incident.title));
    out.push_str(&format!("Incident ID     : {}\n", incident.id));
    out.push_str(&format!(
        "Target Host IP  : {}\n",
        incident.src_ip.as_deref().unwrap_or("N/A")
    ));
    out.push_str(&format!(
        "Correlation     : {}\n",
        incident.correlation_heuristic
    ));
    out.push_str(&format!("Progression     : {}\n", progression_str));
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("INCIDENT RISK & CONFIDENCE ASSESSMENT\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str(&format!(
        "  Incident Risk  : {:.1} / 100\n",
        incident.incident_risk.value
    ));
    out.push_str(&format!("  Severity Level : {}\n", severity_str));
    out.push_str(&format!(
        "  Incident Conf. : {:.1}%\n",
        incident.incident_confidence.value() * 100.0
    ));
    out.push_str(&format!("  Flow Event Count: {}\n", incident.events.len()));
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("ATTACK PROGRESSION TIMELINE\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    for (idx, node) in incident.timeline.iter().enumerate() {
        let time_str = node.timestamp.format("%H:%M:%S%.3f").to_string();
        out.push_str(&format!(
            "  [{}] {} | Stage: {:?} | Cat: {:?} (Event Conf: {:.1}%)\n      Summary: {}\n",
            idx + 1,
            time_str,
            node.stage,
            node.threat_category,
            node.confidence.value() * 100.0,
            node.event_summary
        ));
    }
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("TRACEABLE RISK FACTORS\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    for factor in &incident.risk_factors {
        out.push_str(&format!("  • {}\n", factor));
    }
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("STRUCTURED OBSERVABLE EVIDENCE\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    for ev in &incident.evidence {
        out.push_str(&format!(
            "  [{}] Feature: {} = {} | Weight: {:.2} | Dir: {:?} | Src: {:?}\n",
            ev.id,
            ev.feature_name,
            ev.observed_value,
            ev.importance_weight,
            ev.direction,
            ev.source
        ));
    }
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("GROUNDED CLAIMS & NARRATIVE EXPLANATION\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    for claim in &incident.grounded_claims {
        let refs = if claim.supporting_evidence_ids.is_empty() {
            "".to_string()
        } else {
            format!(" [Ref: {}]", claim.supporting_evidence_ids.join(", "))
        };
        out.push_str(&format!("  • {}{}\n", claim.claim_text, refs));
    }
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("DEFENSIVE POLICY ENGINE & RECOMMENDED RESPONSE\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str(&format!(
        "  Policy ID        : {}\n",
        incident.recommendation.policy_id
    ));
    out.push_str(&format!(
        "  Suggested Action : {:?}\n",
        incident.recommendation.action_type
    ));
    out.push_str(&format!(
        "  Action Summary   : {}\n",
        incident.recommendation.summary
    ));
    out.push_str(&format!(
        "  Rationale        : {}\n",
        incident.recommendation.rationale
    ));
    out.push_str(&format!("  Eligible Actions : {}\n", eligible_str));
    if incident.recommendation.blocked_actions.is_empty() {
        out.push_str("  Blocked Actions  : (None)\n");
    } else {
        for b in &incident.recommendation.blocked_actions {
            out.push_str(&format!(
                "  Blocked Action   : {:?} (Reason: {})\n",
                b.action, b.reason
            ));
        }
    }
    out.push_str(&format!("  Policy Vocabulary: {}\n", vocab_str));
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str("HUMAN DECISION AUTHORITY & AUDIT TRAIL\n");
    out.push_str("──────────────────────────────────────────────────────────\n");
    out.push_str(&format!(
        "  Policy ID        : {}\n",
        incident.audit_trail.policy_id
    ));
    out.push_str(&format!(
        "  Selected Action  : {:?}\n",
        incident.audit_trail.selected_action
    ));
    let status_str = match &incident.audit_trail.human_decision {
        Some(d) => format!("{:?}", d),
        None => "WAITING FOR HUMAN APPROVAL".to_string(),
    };
    out.push_str(&format!("  Decision Status  : {}\n", status_str));
    out.push_str("──────────────────────────────────────────────────────────\n");

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use drishti_domain::*;
    use uuid::Uuid;

    fn build_test_incident() -> Incident {
        Incident {
            id: Uuid::nil(),
            title: "Correlated Threat Incident".into(),
            src_ip: Some("192.168.1.105".into()),
            correlation_heuristic: "SRC_IP_TEMPORAL_WINDOW_60S".into(),
            progression_status: ProgressionStatus::Unconfirmed,
            timeline: vec![],
            events: vec![],
            incident_confidence: Confidence::new(0.443646),
            incident_risk: RiskScore {
                value: 38.8,
                level: Severity::Medium,
            },
            severity: Severity::Medium,
            risk_factors: vec!["Elevated payload volume".into()],
            evidence: vec![],
            explanation: "Model evidence is insufficient to confirm attack progression.".into(),
            grounded_claims: vec![],
            recommendation: Recommendation {
                policy_id: "POL-DEFENSE-RULES-v1.0".into(),
                action_type: ActionType::InspectPayload,
                eligibility: ActionEligibility::PermittedWaitingApproval,
                summary: "Inspect payload".into(),
                rationale: "Confidence below isolation threshold".into(),
                eligible_actions: vec![ActionType::Monitor, ActionType::InspectPayload],
                blocked_actions: vec![BlockedAction {
                    action: ActionType::IsolateHost,
                    reason: "Incident confidence 44.4% < 65% threshold".into(),
                }],
                policy_vocabulary: vec![
                    ActionType::Monitor,
                    ActionType::InspectPayload,
                    ActionType::IsolateHost,
                ],
                is_automated_eligible: false,
            },
            audit_trail: AuditTrail {
                incident_id: Uuid::nil(),
                policy_id: "POL-DEFENSE-RULES-v1.0".into(),
                evaluated_at: chrono::Utc::now(),
                eligible_actions: vec![ActionType::Monitor, ActionType::InspectPayload],
                blocked_actions: vec![BlockedAction {
                    action: ActionType::IsolateHost,
                    reason: "Incident confidence 44.4% < 65% threshold".into(),
                }],
                selected_action: ActionType::InspectPayload,
                eligibility: ActionEligibility::PermittedWaitingApproval,
                policy_rationale: "Rule 3: Confidence < 0.65 prohibits isolation".into(),
                human_decision: None,
            },
            human_decision: None,
            execution_mode: ExecutionMode::MockSkeleton,
        }
    }

    #[test]
    fn test_render_incident_json_canonical_roundtrip() {
        let incident = build_test_incident();
        let json_str = render_incident(&incident, OutputFormat::Json);
        assert!(json_str.starts_with('{'));

        let deserialized: Incident = serde_json::from_str(&json_str)
            .expect("Rendered JSON should deserialize cleanly into Incident");

        assert_eq!(deserialized.title, incident.title);
        assert_eq!(
            deserialized.progression_status,
            ProgressionStatus::Unconfirmed
        );
        assert_eq!(
            deserialized.incident_confidence.value(),
            incident.incident_confidence.value()
        );
        assert_eq!(
            deserialized.incident_risk.value,
            incident.incident_risk.value
        );
        assert_eq!(
            deserialized.recommendation.action_type,
            ActionType::InspectPayload
        );
        assert_eq!(deserialized.recommendation.blocked_actions.len(), 1);
        assert_eq!(
            deserialized.recommendation.blocked_actions[0].action,
            ActionType::IsolateHost
        );
        assert_eq!(
            deserialized.recommendation.blocked_actions[0].reason,
            "Incident confidence 44.4% < 65% threshold"
        );
        assert_eq!(deserialized.human_decision, None);
    }
}
