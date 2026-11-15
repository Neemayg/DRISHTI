import React, { useState } from 'react';
import { Box, Server, Cloud, Shield, Database, Activity, RefreshCw } from 'lucide-react';
import './overview.css';

const MOCK_INTEGRATIONS = [
  { id: 'qradar', name: 'IBM QRadar SIEM', type: 'SIEM', status: 'connected', lastSync: '2 min ago', icon: Database },
  { id: 'crowdstrike', name: 'CrowdStrike Falcon', type: 'Endpoint Security', status: 'connected', lastSync: 'Just now', icon: Shield },
  { id: 'aws', name: 'AWS CloudTrail', type: 'Cloud Log Management', status: 'degraded', lastSync: '15 min ago', icon: Cloud },
  { id: 'splunk', name: 'Splunk Enterprise', type: 'Log Analytics', status: 'offline', lastSync: '2 days ago', icon: Server },
  { id: 'okta', name: 'Okta Identity', type: 'IAM', status: 'connected', lastSync: '5 min ago', icon: Activity },
];

export const IntegrationsScreen = () => {
  const [integrations, setIntegrations] = useState(MOCK_INTEGRATIONS);

  const toggleIntegration = (id: string) => {
    setIntegrations(prev => 
      prev.map(int => int.id === id 
        ? { ...int, status: int.status === 'offline' ? 'connected' : 'offline', lastSync: 'Just now' }
        : int
      )
    );
  };

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">ECOSYSTEM</div>
          <h1 className="page-title">PLATFORM INTEGRATIONS</h1>
          <p className="page-subtitle">Manage inbound data feeds and outbound automated response hooks.</p>
        </div>
        <button 
          className="mono" 
          style={{ 
            backgroundColor: 'var(--color-controlled-cyan)', 
            color: '#000', 
            padding: '12px 24px', 
            border: 'none', 
            borderRadius: '4px',
            cursor: 'pointer',
            fontWeight: 'bold'
          }}
        >
          + ADD INTEGRATION
        </button>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(380px, 1fr))', gap: '24px', flex: 1, alignContent: 'start' }}>
        {integrations.map((int) => (
          <div key={int.id} className="threat-landscape-panel" style={{ padding: '24px', display: 'flex', flexDirection: 'column', gap: '20px' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start' }}>
              <div style={{ display: 'flex', gap: '16px', alignItems: 'center' }}>
                <div style={{ 
                  width: '48px', height: '48px', 
                  backgroundColor: 'rgba(255,255,255,0.03)', 
                  border: '1px solid var(--color-graphite)', 
                  borderRadius: '8px',
                  display: 'flex', alignItems: 'center', justifyContent: 'center',
                  color: 'var(--color-controlled-cyan)'
                }}>
                  <int.icon size={24} />
                </div>
                <div>
                  <h3 style={{ margin: 0, fontSize: '18px', fontWeight: 600 }}>{int.name}</h3>
                  <div className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)', marginTop: '4px' }}>
                    {int.type.toUpperCase()}
                  </div>
                </div>
              </div>
              
              <div 
                onClick={() => toggleIntegration(int.id)}
                style={{
                  width: '44px',
                  height: '24px',
                  backgroundColor: int.status === 'offline' ? 'var(--color-graphite)' : 'var(--color-controlled-cyan)',
                  borderRadius: '12px',
                  position: 'relative',
                  cursor: 'pointer',
                  transition: 'background-color 0.2s'
                }}
              >
                <div style={{
                  width: '18px',
                  height: '18px',
                  backgroundColor: int.status === 'offline' ? '#888' : '#000',
                  borderRadius: '50%',
                  position: 'absolute',
                  top: '3px',
                  left: int.status === 'offline' ? '3px' : '23px',
                  transition: 'left 0.2s, background-color 0.2s'
                }} />
              </div>
            </div>

            <div style={{ borderTop: '1px solid var(--color-graphite)', paddingTop: '16px', display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <div style={{
                  width: '8px', height: '8px', borderRadius: '50%',
                  backgroundColor: int.status === 'connected' ? 'var(--color-controlled-cyan)' : int.status === 'degraded' ? 'var(--color-alert-amber)' : 'var(--color-graphite)'
                }} />
                <span style={{ fontSize: '13px', color: 'var(--color-warm-white)', textTransform: 'capitalize' }}>
                  {int.status}
                </span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px', color: 'var(--color-warm-neutral-gray)', fontSize: '12px' }}>
                <RefreshCw size={12} />
                Synced: {int.lastSync}
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
};
