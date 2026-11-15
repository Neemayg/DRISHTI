use chrono::Utc;
use drishti_domain::{
    ActionEligibility, ActionType, AuditTrail, BlockedAction, Incident, ProgressionStatus,
    Recommendation, Severity,
};

pub struct PolicyEvaluationResult {
    pub recommendation: Recommendation,
    pub audit_trail: AuditTrail,
}

/// Evaluates deterministic defensive policy rules, action eligibility, and audit records.
pub fn evaluate_defensive_policy(incident: &Incident) -> PolicyEvaluationResult {
    let policy_id = "POL-DEFENSE-RULES-v1.0".to_string();

    let policy_vocabulary = vec![
        ActionType::Monitor,
        ActionType::InspectPayload,
        ActionType::IsolateHost,
    ];

    let conf_pct = incident.incident_confidence.value() * 100.0;
    let risk_val = incident.incident_risk.value;
    let is_confirmed = incident.progression_status == ProgressionStatus::Confirmed;

    let mut eligible_actions = vec![ActionType::Monitor, ActionType::InspectPayload];
    let mut blocked_actions = Vec::new();

    let (selected_action, eligibility, summary, rationale) = if incident.severity
        == Severity::Critical
        || (risk_val >= 65.0 && conf_pct >= 65.0 && is_confirmed)
    {
        eligible_actions.push(ActionType::IsolateHost);
        (
            ActionType::IsolateHost,
            ActionEligibility::PermittedWaitingApproval,
            format!(
                "Isolate target host endpoint ({}) & block target ports.",
                incident.src_ip.as_deref().unwrap_or("source host")
            ),
            format!(
                "High-risk incident ({:.1}/100) and confirmed progression. Host isolation permitted waiting operator approval.",
                risk_val
            ),
        )
    } else if risk_val >= 35.0 {
        let (eligibility, reason) = if !is_confirmed && risk_val >= 65.0 {
            let msg = "Host isolation prohibited: Progression sequence is unconfirmed.".to_string();
            (ActionEligibility::ProhibitedByPolicy(msg.clone()), msg)
        } else if conf_pct < 65.0 {
            let msg = format!(
                "Host isolation prohibited: Incident confidence ({:.1}%) is below the 65.0% threshold.",
                conf_pct
            );
            (ActionEligibility::ProhibitedByPolicy(msg.clone()), msg)
        } else {
            eligible_actions.push(ActionType::IsolateHost);
            (ActionEligibility::PermittedWaitingApproval, String::new())
        };

        if matches!(eligibility, ActionEligibility::ProhibitedByPolicy(_)) {
            blocked_actions.push(BlockedAction {
                action: ActionType::IsolateHost,
                reason,
            });
        }

        (
            ActionType::InspectPayload,
            eligibility,
            format!(
                "Inspect active traffic sessions from host {}.",
                incident.src_ip.as_deref().unwrap_or("source host")
            ),
            format!(
                "Moderate-risk incident ({:.1}/100, Incident Conf: {:.1}%). Containment is withheld by policy.",
                risk_val, conf_pct
            ),
        )
    } else {
        (
            ActionType::Monitor,
            ActionEligibility::PermittedWaitingApproval,
            format!(
                "Observe source IP behavior ({}) & record telemetry logs.",
                incident.src_ip.as_deref().unwrap_or("source host")
            ),
            format!(
                "Low-risk incident ({:.1}/100). Baseline monitoring permitted waiting operator review.",
                risk_val
            ),
        )
    };

    let recommendation = Recommendation {
        policy_id: policy_id.clone(),
        action_type: selected_action,
        eligibility: eligibility.clone(),
        summary,
        rationale: rationale.clone(),
        eligible_actions: eligible_actions.clone(),
        blocked_actions: blocked_actions.clone(),
        policy_vocabulary,
        is_automated_eligible: false,
    };

    let audit_trail = AuditTrail {
        incident_id: incident.id,
        policy_id,
        evaluated_at: Utc::now(),
        eligible_actions,
        blocked_actions,
        selected_action,
        eligibility,
        policy_rationale: rationale,
        human_decision: incident.human_decision.clone(),
    };

    PolicyEvaluationResult {
        recommendation,
        audit_trail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use drishti_domain::{Confidence, RiskScore, Severity};
    use uuid::Uuid;

    #[test]
    fn test_unconfirmed_progression_prohibits_isolation() {
        let incident = Incident {
            id: Uuid::new_v4(),
            title: "Test".into(),
            src_ip: Some("192.168.1.1".into()),
            correlation_heuristic: "Heuristic v0.1".into(),
            progression_status: ProgressionStatus::Unconfirmed,
            timeline: vec![],
            events: vec![],
            incident_confidence: Confidence::new(0.40),
            incident_risk: RiskScore {
                value: 70.0,
                level: Severity::High,
            },
            severity: Severity::High,
            risk_factors: vec![],
            evidence: vec![],
            explanation: "Explanation".into(),
            grounded_claims: vec![],
            recommendation: Recommendation {
                policy_id: "POL-1".into(),
                action_type: ActionType::Monitor,
                eligibility: ActionEligibility::Ineligible,
                summary: "Summary".into(),
                rationale: "Rationale".into(),
                eligible_actions: vec![ActionType::Monitor],
                blocked_actions: vec![],
                policy_vocabulary: vec![
                    ActionType::Monitor,
                    ActionType::InspectPayload,
                    ActionType::IsolateHost,
                ],
                is_automated_eligible: false,
            },
            audit_trail: AuditTrail {
                incident_id: Uuid::new_v4(),
                policy_id: "POL-1".into(),
                evaluated_at: Utc::now(),
                eligible_actions: vec![ActionType::Monitor],
                blocked_actions: vec![],
                selected_action: ActionType::Monitor,
                eligibility: ActionEligibility::Ineligible,
                policy_rationale: "Rationale".into(),
                human_decision: None,
            },
            human_decision: None,
            execution_mode: drishti_domain::ExecutionMode::MockSkeleton,
        };

        let result = evaluate_defensive_policy(&incident);
        assert_eq!(
            result.recommendation.action_type,
            ActionType::InspectPayload
        );
        assert!(matches!(
            result.recommendation.eligibility,
            ActionEligibility::ProhibitedByPolicy(_)
        ));
    }
}
