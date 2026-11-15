import React from 'react';
import { useNavigate } from 'react-router-dom';
import { ShieldAlert, ChevronRight } from 'lucide-react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import './overview.css'; // Reuse existing layout classes

export const IncidentsScreen = () => {
  const { incidents } = useThreatStore();
  const navigate = useNavigate();

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">ACTIVE INCIDENTS</div>
          <h1 className="page-title">INCIDENT MANAGEMENT</h1>
          <p className="page-subtitle">Currently tracking <strong className="text-cyan">{incidents.length}</strong> active security incidents.</p>
        </div>
      </div>

      <div className="threat-landscape-panel" style={{ flex: 1, display: 'flex', flexDirection: 'column' }}>
        <div className="panel-header">
          <h2 className="panel-title">INCIDENT LOG</h2>
        </div>
        
        <div style={{ flex: 1, padding: '24px', display: 'flex', flexDirection: 'column', gap: '8px', overflowY: 'auto' }}>
          {incidents.length === 0 ? (
            <div style={{ padding: '48px', textAlign: 'center', color: 'var(--color-warm-neutral-gray)' }}>
              No active incidents. The environment is currently secure.
            </div>
          ) : (
            incidents.map((incident) => (
              <div 
                key={incident.id} 
                onClick={() => navigate(`/incidents/${incident.id}`)}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '24px',
                  padding: '16px 24px',
                  backgroundColor: 'rgba(255,255,255,0.02)',
                  border: '1px solid var(--color-graphite)',
                  borderRadius: '6px',
                  cursor: 'pointer',
                  transition: 'all 0.2s'
                }}
                onMouseOver={(e) => e.currentTarget.style.backgroundColor = 'rgba(255,255,255,0.05)'}
                onMouseOut={(e) => e.currentTarget.style.backgroundColor = 'rgba(255,255,255,0.02)'}
              >
                <div style={{ color: incident.threat.riskScore > 50 ? 'var(--color-red)' : 'var(--color-controlled-cyan)' }}>
                  <ShieldAlert size={24} />
                </div>
                
                <div style={{ flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'baseline', gap: '12px', marginBottom: '4px' }}>
                    <span className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)' }}>
                      INC-{incident.id.slice(0, 6)}
                    </span>
                    <span style={{ fontSize: '16px', fontWeight: 600 }}>
                      {incident.threat.classification}
                    </span>
                  </div>
                  <div style={{ fontSize: '13px', color: 'var(--color-warm-neutral-gray)' }}>
                    Detected {new Date(incident.timestamp).toLocaleString()}
                  </div>
                </div>

                <div style={{ textAlign: 'right', display: 'flex', flexDirection: 'column', alignItems: 'flex-end', gap: '4px' }}>
                  <div style={{ fontSize: '11px', fontFamily: 'var(--font-mono)', color: 'var(--color-warm-neutral-gray)' }}>
                    RISK
                  </div>
                  <div style={{ fontSize: '18px', fontWeight: 600, color: incident.threat.riskScore > 50 ? 'var(--color-red)' : 'var(--color-warm-white)' }}>
                    {incident.threat.riskScore}
                  </div>
                </div>

                <div style={{ marginLeft: '16px', color: 'var(--color-graphite)' }}>
                  <ChevronRight size={20} />
                </div>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
};
