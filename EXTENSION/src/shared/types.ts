export interface EvidenceItem {
  feature: string;
  value: string;
  significance: string;
  source: string;
}

export interface ThreatResult {
  incident_id: string;
  timestamp: string;
  threat: {
    is_malicious: boolean;
    classification: string;
  };
  confidence_score: number;
  risk_score: number;
  severity: 'LOW' | 'MEDIUM' | 'HIGH' | 'CRITICAL';
  evidence: EvidenceItem[];
  explanation: string;
  recommendation: string;
  decision_state: 'PENDING' | 'INVESTIGATING' | 'APPROVED' | 'REJECTED' | 'DEFERRED';
}

export type DecisionType = 'investigate' | 'approve' | 'reject' | 'defer';

// Message types between popup and background
export type ExtensionMessage = 
  | { type: 'GET_CURRENT_THREAT'; url?: string }
  | { type: 'SET_DECISION'; decision: DecisionType; incident_id: string };
