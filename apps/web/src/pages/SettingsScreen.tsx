import React, { useState } from 'react';
import { Settings, Shield, Zap, Eye, Database, Key } from 'lucide-react';
import './overview.css';

export const SettingsScreen = () => {
  const [mlStrictness, setMlStrictness] = useState(85);
  const [autoBlock, setAutoBlock] = useState(false);
  const [darkMode, setDarkMode] = useState(true);

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">CONFIGURATION</div>
          <h1 className="page-title">SYSTEM SETTINGS</h1>
          <p className="page-subtitle">Configure DRISHTI core engine parameters and UI preferences.</p>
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
          SAVE CHANGES
        </button>
      </div>

      <div style={{ display: 'flex', gap: '24px', flex: 1, minHeight: 0 }}>
        {/* Settings Navigation Sidebar */}
        <div className="threat-landscape-panel" style={{ width: '250px', padding: '16px', display: 'flex', flexDirection: 'column', gap: '8px' }}>
          <div style={{ padding: '12px 16px', backgroundColor: 'rgba(255,255,255,0.05)', borderRadius: '6px', color: 'var(--color-controlled-cyan)', display: 'flex', gap: '12px', alignItems: 'center', cursor: 'pointer' }}>
            <Shield size={18} />
            <span style={{ fontWeight: 600 }}>ML Engine</span>
          </div>
          <div style={{ padding: '12px 16px', color: 'var(--color-warm-neutral-gray)', display: 'flex', gap: '12px', alignItems: 'center', cursor: 'pointer' }}>
            <Zap size={18} />
            <span>Remediation</span>
          </div>
          <div style={{ padding: '12px 16px', color: 'var(--color-warm-neutral-gray)', display: 'flex', gap: '12px', alignItems: 'center', cursor: 'pointer' }}>
            <Eye size={18} />
            <span>Appearance</span>
          </div>
          <div style={{ padding: '12px 16px', color: 'var(--color-warm-neutral-gray)', display: 'flex', gap: '12px', alignItems: 'center', cursor: 'pointer' }}>
            <Key size={18} />
            <span>API Keys</span>
          </div>
          <div style={{ padding: '12px 16px', color: 'var(--color-warm-neutral-gray)', display: 'flex', gap: '12px', alignItems: 'center', cursor: 'pointer' }}>
            <Database size={18} />
            <span>Data Retention</span>
          </div>
        </div>

        {/* Settings Content Area */}
        <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: '24px', overflowY: 'auto' }}>
          <div className="threat-landscape-panel" style={{ padding: '32px', display: 'flex', flexDirection: 'column', gap: '32px' }}>
            <div>
              <h2 style={{ margin: '0 0 8px 0', fontSize: '20px' }}>Machine Learning Inference Strictness</h2>
              <p style={{ margin: 0, color: 'var(--color-warm-neutral-gray)', fontSize: '14px', lineHeight: '1.5' }}>
                Adjust the confidence threshold required for the SOTA-MAX model to classify an anomaly as malicious. Lowering the threshold increases sensitivity but may generate false positives.
              </p>
            </div>

            <div>
              <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: '16px' }}>
                <span className="mono" style={{ color: 'var(--color-warm-neutral-gray)', fontSize: '13px' }}>LENIENT</span>
                <span className="mono" style={{ color: 'var(--color-controlled-cyan)', fontSize: '14px', fontWeight: 'bold' }}>{mlStrictness}%</span>
                <span className="mono" style={{ color: 'var(--color-red)', fontSize: '13px' }}>PARANOID</span>
              </div>
              <input 
                type="range" 
                min="50" 
                max="99" 
                value={mlStrictness} 
                onChange={(e) => setMlStrictness(parseInt(e.target.value))}
                style={{
                  width: '100%',
                  accentColor: 'var(--color-controlled-cyan)',
                  cursor: 'pointer'
                }}
              />
            </div>
          </div>

          <div className="threat-landscape-panel" style={{ padding: '32px', display: 'flex', flexDirection: 'column', gap: '32px' }}>
            <div>
              <h2 style={{ margin: '0 0 8px 0', fontSize: '20px' }}>Automated Remediation</h2>
              <p style={{ margin: 0, color: 'var(--color-warm-neutral-gray)', fontSize: '14px', lineHeight: '1.5' }}>
                Configure how the DRISHTI decision engine interacts with your firewalls and IAM endpoints.
              </p>
            </div>

            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '16px', backgroundColor: 'rgba(255,255,255,0.02)', border: '1px solid var(--color-graphite)', borderRadius: '8px' }}>
              <div>
                <div style={{ fontSize: '16px', fontWeight: 600, marginBottom: '4px' }}>Auto-Block Critical Threats</div>
                <div style={{ fontSize: '13px', color: 'var(--color-warm-neutral-gray)' }}>Instantly deploy blocking rules to perimeter firewalls for risk scores &gt; 90.</div>
              </div>
              <div 
                onClick={() => setAutoBlock(!autoBlock)}
                style={{
                  width: '44px',
                  height: '24px',
                  backgroundColor: autoBlock ? 'var(--color-controlled-cyan)' : 'var(--color-graphite)',
                  borderRadius: '12px',
                  position: 'relative',
                  cursor: 'pointer',
                  transition: 'background-color 0.2s'
                }}
              >
                <div style={{
                  width: '18px',
                  height: '18px',
                  backgroundColor: autoBlock ? '#000' : '#888',
                  borderRadius: '50%',
                  position: 'absolute',
                  top: '3px',
                  left: autoBlock ? '23px' : '3px',
                  transition: 'left 0.2s, background-color 0.2s'
                }} />
              </div>
            </div>
          </div>

        </div>
      </div>
    </div>
  );
};
