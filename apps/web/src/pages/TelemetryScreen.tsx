import React from 'react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import './overview.css';

export const TelemetryScreen = () => {
  const { logs } = useThreatStore();

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">TELEMETRY</div>
          <h1 className="page-title">LIVE EVENT STREAM</h1>
          <p className="page-subtitle">Raw signals and processing states.</p>
        </div>
      </div>

      <div className="threat-landscape-panel" style={{ flex: 1, overflow: 'hidden' }}>
        <div className="panel-header">
          <h2 className="panel-title">NETWORK EVENTS</h2>
          <span className="badge">STREAMING</span>
        </div>
        
        <div style={{ padding: '24px', flex: 1, overflowY: 'auto', fontFamily: 'var(--font-mono)', fontSize: '12px', color: 'var(--color-warm-neutral-gray)', display: 'flex', flexDirection: 'column', gap: '12px' }}>
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 2fr 2fr 1fr 1fr', color: 'var(--color-warm-white)', paddingBottom: '12px', borderBottom: '1px solid var(--color-graphite)', position: 'sticky', top: 0, backgroundColor: 'var(--color-deep-charcoal)' }}>
            <span>TIME</span>
            <span>SOURCE</span>
            <span>DESTINATION</span>
            <span>PROTOCOL</span>
            <span>SENSOR</span>
          </div>
          
          {logs.slice(0, 100).map((log, i) => (
            <div key={i} style={{ display: 'grid', gridTemplateColumns: '1fr 2fr 2fr 1fr 1fr', opacity: 1 - (i * 0.05) }}>
              <span>{new Date(log.timestamp).toLocaleTimeString()}</span>
              <span className={log.threat_indicator > 0.5 ? 'text-red' : ''}>{log.source_ip}:{log.source_port}</span>
              <span>{log.destination_ip}:{log.destination_port}</span>
              <span>{log.protocol}</span>
              <span className="text-cyan">{log.sensor?.slice(0,10) || 'IBM-01'}</span>
            </div>
          ))}
          
          {logs.length === 0 && (
            <div style={{ opacity: 0.5, paddingTop: '24px' }}>Waiting for telemetry signals...</div>
          )}
        </div>
      </div>
    </div>
  );
};
