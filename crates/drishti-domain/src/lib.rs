use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Top-level canonical container representing a security decision for a single telemetry event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThreatResult {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub context: ThreatContext,
    pub classification: ThreatClassification,
    pub severity: Severity,
    pub confidence: Confidence,
    pub risk_score: RiskScore,
    pub risk_factors: Vec<String>,
    pub evidence: Vec<Evidence>,
    pub explanation: String,
    pub grounded_claims: Vec<GroundedClaim>,
    pub recommendation: Recommendation,
    pub human_decision: Option<HumanDecision>,
    pub execution_mode: ExecutionMode,
}

/// Validation status of an attack progression sequence.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProgressionStatus {
    Confirmed,
    Unconfirmed,
    None,
}

/// Stages of an attack progression within a correlated Incident.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum IncidentStage {
    Reconnaissance,
    Scanning,
    ExploitationAttempt,
    DataExfiltration,
    ContextEvent,
    Unspecified,
}

/// A chronological node in an Incident attack timeline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineNode {
    pub timestamp: DateTime<Utc>,
    pub stage: IncidentStage,
    pub event_summary: String,
    pub threat_category: ThreatCategory,
    pub confidence: Confidence,
}

/// Correlated multi-event Security Incident container.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Incident {
    pub id: Uuid,
    pub title: String,
    pub src_ip: Option<String>,
    pub correlation_heuristic: String,
    pub progression_status: ProgressionStatus,
    pub timeline: Vec<TimelineNode>,
    pub events: Vec<ThreatResult>,
    pub incident_confidence: Confidence,
    pub incident_risk: RiskScore,
    pub severity: Severity,
    pub risk_factors: Vec<String>,
    pub evidence: Vec<Evidence>,
    pub explanation: String,
    pub grounded_claims: Vec<GroundedClaim>,
    pub recommendation: Recommendation,
    pub audit_trail: AuditTrail,
    pub human_decision: Option<HumanDecision>,
    pub execution_mode: ExecutionMode,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExecutionMode {
    /// Live execution with connected ML model
    Production,
    /// Fixture / Mock skeleton execution for testing
    MockSkeleton,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThreatCategory {
    Normal,
    Exploitation,
    Botnet,
    DoS,
    Probe,
    Other,
    Unknown(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThreatClassification {
    pub category: ThreatCategory,
    pub family_name: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Confidence(pub f64);

impl Confidence {
    pub fn new(val: f64) -> Self {
        Self(val.clamp(0.0, 1.0))
    }
    pub fn value(&self) -> f64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct RiskScore {
    pub value: f64,
    pub level: Severity,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EvidenceDirection {
    IncreasedRisk,
    Baseline,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EvidenceSource {
    ModelAttribution,
    TelemetryContext,
}

/// Structured observable evidence factor supporting a security decision.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Evidence {
    pub id: String,
    pub feature_name: String,
    pub observed_value: String,
    pub importance_weight: f64,
    pub direction: EvidenceDirection,
    pub source: EvidenceSource,
}

/// A natural-language explanation claim tied directly to supporting evidence IDs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GroundedClaim {
    pub claim_text: String,
    pub supporting_evidence_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThreatContext {
    pub protocol: String,
    pub src_ip: Option<String>,
    pub dst_ip: Option<String>,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub duration_sec: f64,
    pub src_bytes: u64,
    pub dst_bytes: u64,
    pub src_pkts: u64,
    pub dst_pkts: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionType {
    BlockPort,
    IsolateHost,
    InspectPayload,
    Monitor,
    NoAction,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionEligibility {
    PermittedWaitingApproval,
    ProhibitedByPolicy(String),
    Ineligible,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockedAction {
    pub action: ActionType,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Recommendation {
    pub policy_id: String,
    pub action_type: ActionType,
    pub eligibility: ActionEligibility,
    pub summary: String,
    pub rationale: String,
    pub eligible_actions: Vec<ActionType>,
    pub blocked_actions: Vec<BlockedAction>,
    pub policy_vocabulary: Vec<ActionType>,
    pub is_automated_eligible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuditTrail {
    pub incident_id: Uuid,
    pub policy_id: String,
    pub evaluated_at: DateTime<Utc>,
    pub eligible_actions: Vec<ActionType>,
    pub blocked_actions: Vec<BlockedAction>,
    pub selected_action: ActionType,
    pub eligibility: ActionEligibility,
    pub policy_rationale: String,
    pub human_decision: Option<HumanDecision>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum OperatorChoice {
    Approve,
    Override,
    Dismiss,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HumanDecision {
    pub operator_id: String,
    pub decision: OperatorChoice,
    pub notes: String,
    pub decided_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confidence_clamping() {
        let c1 = Confidence::new(1.5);
        assert_eq!(c1.value(), 1.0);

        let c2 = Confidence::new(-0.2);
        assert_eq!(c2.value(), 0.0);
    }

    #[test]
    fn test_threat_result_serialization() {
        let res = ThreatResult {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            context: ThreatContext {
                protocol: "tcp".into(),
                src_ip: Some("192.168.1.50".into()),
                dst_ip: Some("10.0.0.1".into()),
                src_port: Some(44332),
                dst_port: Some(80),
                duration_sec: 150.0,
                src_bytes: 10500,
                dst_bytes: 500,
                src_pkts: 50,
                dst_pkts: 5,
            },
            classification: ThreatClassification {
                category: ThreatCategory::Exploitation,
                family_name: Some("Buffer Overflow Attempt".into()),
            },
            severity: Severity::High,
            confidence: Confidence::new(0.85),
            risk_score: RiskScore {
                value: 78.5,
                level: Severity::High,
            },
            risk_factors: vec!["High src_bytes ratio".into()],
            evidence: vec![Evidence {
                id: "EV-001".into(),
                feature_name: "src_bytes".into(),
                observed_value: "10500".into(),
                importance_weight: 0.42,
                direction: EvidenceDirection::IncreasedRisk,
                source: EvidenceSource::TelemetryContext,
            }],
            explanation: "High outbound byte volume detected.".into(),
            grounded_claims: vec![GroundedClaim {
                claim_text: "High outbound byte volume contributed to risk.".into(),
                supporting_evidence_ids: vec!["EV-001".into()],
            }],
            recommendation: Recommendation {
                policy_id: "POL-HOST-ISOLATION-01".into(),
                action_type: ActionType::IsolateHost,
                eligibility: ActionEligibility::PermittedWaitingApproval,
                summary: "Isolate host 192.168.1.50".into(),
                rationale: "Exploitation attempt detected with high severity.".into(),
                eligible_actions: vec![
                    ActionType::Monitor,
                    ActionType::InspectPayload,
                    ActionType::IsolateHost,
                ],
                blocked_actions: vec![],
                policy_vocabulary: vec![
                    ActionType::Monitor,
                    ActionType::InspectPayload,
                    ActionType::IsolateHost,
                ],
                is_automated_eligible: false,
            },
            human_decision: None,
            execution_mode: ExecutionMode::MockSkeleton,
        };

        let json = serde_json::to_string(&res).expect("serialization failed");
        let deserialized: ThreatResult =
            serde_json::from_str(&json).expect("deserialization failed");
        assert_eq!(res, deserialized);
    }
}
