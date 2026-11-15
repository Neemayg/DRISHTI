export type RiskLevel = 'Low' | 'Medium' | 'High' | 'Critical';

export type DecisionStatus = 'pending' | 'investigating' | 'approved' | 'rejected' | 'resolved';

export interface EvidenceItem {
  id: string;
  source: string;
  timestamp: string;
  field?: string;
  observedValue?: string | number;
  significance: string;
}

export interface Recommendation {
  action: string;
  rationale: string;
  urgency?: 'low' | 'medium' | 'high' | 'critical';
}

export interface SecurityDecisionRecord {
  id: string;
  timestamp: string;

  threat: {
    isMalicious: boolean;
    classification: string;
    riskLevel: RiskLevel;
    riskScore: number;
    confidence: number;
  };

  context: {
    source?: string;
    destination?: string;
    affectedEntity?: string;
    protocol?: string;
    relatedEvents?: string[];
  };

  evidence: EvidenceItem[];

  explanation: {
    summary: string;
    factors: string[];
    uncertainty?: string;
  };

  recommendation?: Recommendation;

  decision: {
    status: DecisionStatus;
    actor?: string;
    timestamp?: string;
    note?: string;
  };

  model: {
    name?: string;
    version: string;
  };

  raw_log_id?: string;
}
