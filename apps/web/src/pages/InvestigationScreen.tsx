import React from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { Target, Activity, ShieldAlert, GitCommit, Search, CheckCircle } from 'lucide-react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import './investigation.css';

export const InvestigationScreen = () => {
  const { id } = useParams();
  const { incidents, updateDecision } = useThreatStore();
  const navigate = useNavigate();
  
  const incident = incidents.find(i => i.id === id) || incidents[0];
  
  if (!incident) {
    return (
      <div className="investigation-container" style={{ alignItems: 'center', justifyContent: 'center' }}>
        <h2 className="mono text-cyan">NO ACTIVE INCIDENTS</h2>
        <button onClick={() => navigate('/overview')} style={{ padding: '8px 16px', border: '1px solid var(--color-cyan)', marginTop: '16px' }}>RETURN TO OVERVIEW</button>
      </div>
    );
  }
  
  const evidence = incident.evidence || [];

  return (
    <div className="investigation-container">
      <div className="investigation-header">
        <div className="eyebrow mono">INVESTIGATION / {incident.id}</div>
        <h1 className="page-title">{incident.threat.classification.toUpperCase()}</h1>
        <p className="page-subtitle text-red">High Risk Incident · Requires Human Decision</p>
      </div>

      <div className="investigation-layout">
        {/* LEFT: Attack narrative timeline */}
        <div className="investigation-col col-timeline">
          <h3 className="col-title mono">ATTACK TIMELINE</h3>
          <div className="timeline-container">
            {evidence.map((ev, idx) => (
              <div className={`timeline-event ${idx === evidence.length - 1 ? 'active' : ''}`} key={ev.id}>
                <div className="event-time mono">{new Date(ev.timestamp).toLocaleTimeString([], {hour: '2-digit', minute:'2-digit'})}</div>
                <div className={`event-dot ${idx === evidence.length - 1 ? 'pulse-red' : ''}`}></div>
                <div className="event-content">
                  <div className={`event-title ${idx === evidence.length - 1 ? 'text-red' : ''}`}>{ev.significance}</div>
                  <div className="event-desc">{ev.field}: {ev.observedValue}</div>
                </div>
              </div>
            ))}
            
            <div className="timeline-conclusion">
              <ShieldAlert size={16} />
              <span>{incident.threat.classification.toUpperCase()}</span>
            </div>
          </div>
        </div>

        {/* CENTER: Evidence relationship graph */}
        <div className="investigation-col col-graph">
          <h3 className="col-title mono">EVIDENCE GRAPH</h3>
          <div className="graph-canvas focused">
            <div className="optical-focus-ring graph-ring"></div>
            
            <div className="graph-center text-red">
              <Target size={32} />
              <div className="graph-center-label mono">RISK {incident.threat.riskScore}</div>
            </div>
            
            {evidence.slice(0, 4).map((ev, i) => (
              <React.Fragment key={ev.id}>
                <div className={`graph-node gn-${i+1}`}>
                  <div className="gn-label">OBSERVED</div>
                  <div className="gn-value">{ev.observedValue}</div>
                </div>
                <div className={`graph-edge ge-${i+1}`}></div>
              </React.Fragment>
            ))}
            
          </div>
          <div className="graph-caption">
            <Activity size={14} className="text-electric-blue" />
            <span className="mono text-electric-blue">{evidence.length} CORRELATED SIGNALS / 1 NARRATIVE</span>
          </div>
        </div>

        {/* RIGHT: Decision rail */}
        <div className="investigation-col col-decision">
          <h3 className="col-title mono">INTELLIGENCE</h3>
          
          <div className="intelligence-card risk-card">
            <div className="risk-header">
              <span className="risk-label mono">RISK</span>
              <span className="risk-value text-red">{incident.threat.riskScore}</span>
            </div>
            <div className="risk-level text-red">{incident.threat.riskLevel.toUpperCase()}</div>
            <div className="confidence mono">CONFIDENCE {(incident.threat.confidenceScore * 100).toFixed(0)}%</div>
          </div>

          <div className="intelligence-card">
            <div className="card-label mono">EXPLANATION</div>
            <div className="card-text">
              {incident.explanation?.context || `A sequence of anomalous events triggered a ${incident.threat.classification} alert.`}
            </div>
          </div>

          <div className="intelligence-card recommendation-card">
            <div className="card-label mono text-cyan">RECOMMENDED</div>
            <div className="card-text">
              {incident.recommendation?.action || "Investigate source activity and isolate if compromise is confirmed."}
            </div>
          </div>

          <div className="human-decision-panel">
            <div className="hd-header mono">HUMAN DECISION</div>
            <div className="hd-subtitle">Current status: {incident.decision.status.toUpperCase()}</div>
            
            <div className="hd-actions">
              <button className="hd-btn btn-investigate" onClick={() => updateDecision(incident.id, 'investigating')}>INVESTIGATE</button>
              <button className="hd-btn btn-reject" onClick={() => updateDecision(incident.id, 'rejected')}>REJECT</button>
              <button className="hd-btn btn-approve" onClick={() => updateDecision(incident.id, 'approved')}>APPROVE</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
