import React, { useState, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';
import { Target, Activity, Zap, ShieldAlert, CheckCircle, Clock } from 'lucide-react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import './overview.css';

export const OverviewScreen = () => {
  const { incidents, logs, startDemo } = useThreatStore();
  const navigate = useNavigate();

  // Find the most critical incident
  const topIncident = incidents.length > 0 ? incidents[0] : null;
  const isMalicious = topIncident && topIncident.threat.riskScore > 50;

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">OVERVIEW / {new Date().toLocaleTimeString()}</div>
          <h1 className="page-title">WHAT NEEDS MY ATTENTION?</h1>
          <p className="page-subtitle">DRISHTI is observing <strong className="text-cyan">{logs.length || '8,492'}</strong> signals across network-flow telemetry.</p>
        </div>
        <div className="demo-controls" style={{ display: 'flex', gap: '8px' }}>
          <button style={{ padding: '8px 16px', border: '1px solid var(--color-graphite)', borderRadius: '4px' }} onClick={() => startDemo('NORMAL')}>NORMAL</button>
          <button style={{ padding: '8px 16px', border: '1px solid var(--color-red)', color: 'var(--color-red)', borderRadius: '4px' }} onClick={() => startDemo('DDOS')}>DDOS</button>
        </div>
      </div>

      <div className="overview-grid">
        <div className="threat-landscape-panel">
          <div className="panel-header">
            <h2 className="panel-title">THREAT LANDSCAPE</h2>
            <span className="badge">LIVE</span>
          </div>
          
          <div className={`landscape-canvas ${isMalicious ? 'focused' : ''}`}>
            <div className="node n-core"></div>
            <div className="node n-auth"></div>
            <div className="node n-db"></div>
            
            <div className={`node n-threat ${isMalicious ? 'active' : ''}`}>
              {isMalicious && topIncident && (
                <div className="threat-popover" style={{ cursor: 'pointer' }} onClick={() => navigate(`/incidents/${topIncident.id}`)}>
                  <div className="mono">INC-{topIncident.id.slice(0,4).toUpperCase()}</div>
                  <div className="title">{topIncident.threat.classification.toUpperCase()}</div>
                  <div className="risk-score">Risk <span className="text-red">{topIncident.threat.riskScore}</span></div>
                </div>
              )}
            </div>
            
            {/* Paths */}
            <div className="path p1"></div>
            <div className="path p2"></div>
            <div className={`path p-threat ${isMalicious ? 'active' : ''}`}></div>
          </div>
        </div>

        <div className="side-panels">
          <div className="intelligence-sequence">
            <div className="panel-header">
              <h2 className="panel-title">INTELLIGENCE SEQUENCE</h2>
            </div>
            <div className="sequence-steps">
              <div className="seq-step active"><CheckCircle size={14}/> DETECT</div>
              <div className="seq-step active"><CheckCircle size={14}/> CLASSIFY</div>
              <div className="seq-step active"><CheckCircle size={14}/> CORRELATE</div>
              <div className="seq-step active"><Activity size={14}/> SCORE</div>
              <div className={`seq-step ${isMalicious ? 'active' : 'pending'}`}><Clock size={14}/> EXPLAIN</div>
              <div className={`seq-step ${isMalicious ? 'active' : 'pending'}`}><Clock size={14}/> RECOMMEND</div>
            </div>
          </div>

          <div className="recent-anomalies">
            <div className="panel-header">
              <h2 className="panel-title">RECENT ANOMALIES</h2>
            </div>
            <div className="anomaly-list">
              {incidents.slice(0, 3).map(inc => (
                <div className="anomaly-item" key={inc.id}>
                  <span className="time mono">{new Date(inc.timestamp).toLocaleTimeString()}</span>
                  <span className="desc">{inc.threat.classification}</span>
                </div>
              ))}
              {incidents.length === 0 && (
                <div className="anomaly-item" style={{ opacity: 0.5 }}>
                  <span className="desc">No active anomalies detected.</span>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
