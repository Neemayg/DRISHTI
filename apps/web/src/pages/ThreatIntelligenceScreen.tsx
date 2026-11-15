import React, { useMemo } from 'react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import { ShieldAlert, Crosshair, Globe, Database, Activity } from 'lucide-react';
import './overview.css';

export const ThreatIntelligenceScreen = () => {
  const { incidents } = useThreatStore();

  const uniqueIocs = useMemo(() => {
    const ips = new Set<string>();
    const iocList: Array<{ type: string, value: string, severity: string, source: string, seenAt: string }> = [];
    
    incidents.forEach(inc => {
      if (inc.threat.isMalicious && inc.context.source && !ips.has(inc.context.source)) {
        ips.add(inc.context.source);
        iocList.push({
          type: 'IPv4',
          value: inc.context.source,
          severity: inc.threat.riskLevel,
          source: inc.model.name || 'SOTA-MAX',
          seenAt: new Date(inc.timestamp).toLocaleTimeString()
        });
      }
    });
    return iocList;
  }, [incidents]);

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">GLOBAL FEEDS</div>
          <h1 className="page-title">THREAT INTELLIGENCE</h1>
          <p className="page-subtitle">Live indicators of compromise (IoC) and behavioral signatures.</p>
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 300px', gap: '24px', flex: 1, minHeight: 0 }}>
        {/* Left Column - Main Grid */}
        <div style={{ display: 'flex', flexDirection: 'column', gap: '24px', minHeight: 0 }}>
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr 1fr', gap: '24px' }}>
            <div className="threat-landscape-panel" style={{ padding: '24px', display: 'flex', flexDirection: 'column', gap: '12px' }}>
              <div style={{ color: 'var(--color-controlled-cyan)' }}><Globe size={24} /></div>
              <div className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)' }}>ACTIVE MALICIOUS IPs</div>
              <div style={{ fontSize: '32px', fontWeight: 700 }}>{uniqueIocs.length}</div>
            </div>
            <div className="threat-landscape-panel" style={{ padding: '24px', display: 'flex', flexDirection: 'column', gap: '12px' }}>
              <div style={{ color: 'var(--color-red)' }}><Crosshair size={24} /></div>
              <div className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)' }}>SIGNATURE HITS (24h)</div>
              <div style={{ fontSize: '32px', fontWeight: 700 }}>{(incidents.length * 2.4).toFixed(0)}</div>
            </div>
            <div className="threat-landscape-panel" style={{ padding: '24px', display: 'flex', flexDirection: 'column', gap: '12px' }}>
              <div style={{ color: 'var(--color-alert-amber)' }}><Database size={24} /></div>
              <div className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)' }}>INGEST RATE</div>
              <div style={{ fontSize: '32px', fontWeight: 700 }}>12.4k/s</div>
            </div>
          </div>

          <div className="threat-landscape-panel" style={{ flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0 }}>
            <div className="panel-header">
              <h2 className="panel-title">OBSERVED INDICATORS OF COMPROMISE</h2>
            </div>
            <div style={{ flex: 1, padding: '24px', overflowY: 'auto' }}>
              <table style={{ width: '100%', borderCollapse: 'collapse', textAlign: 'left' }}>
                <thead>
                  <tr className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)', borderBottom: '1px solid var(--color-graphite)' }}>
                    <th style={{ paddingBottom: '12px', paddingRight: '16px' }}>TYPE</th>
                    <th style={{ paddingBottom: '12px', paddingRight: '16px' }}>INDICATOR</th>
                    <th style={{ paddingBottom: '12px', paddingRight: '16px' }}>SEVERITY</th>
                    <th style={{ paddingBottom: '12px', paddingRight: '16px' }}>DETECTION SOURCE</th>
                    <th style={{ paddingBottom: '12px' }}>LAST SEEN</th>
                  </tr>
                </thead>
                <tbody>
                  {uniqueIocs.length === 0 ? (
                    <tr>
                      <td colSpan={5} style={{ padding: '48px 0', textAlign: 'center', color: 'var(--color-warm-neutral-gray)' }}>
                        No active indicators in the current session.
                      </td>
                    </tr>
                  ) : (
                    uniqueIocs.map((ioc, idx) => (
                      <tr key={idx} style={{ borderBottom: '1px solid rgba(255,255,255,0.05)' }}>
                        <td style={{ padding: '16px 16px 16px 0', fontSize: '13px', color: 'var(--color-warm-neutral-gray)' }}>{ioc.type}</td>
                        <td className="mono" style={{ padding: '16px 16px 16px 0', fontSize: '14px', color: 'var(--color-controlled-cyan)' }}>{ioc.value}</td>
                        <td style={{ padding: '16px 16px 16px 0' }}>
                          <span style={{ 
                            fontSize: '11px', 
                            textTransform: 'uppercase', 
                            padding: '4px 8px', 
                            borderRadius: '4px',
                            backgroundColor: ioc.severity === 'High' || ioc.severity === 'Critical' ? 'rgba(255,60,60,0.1)' : 'rgba(255,170,0,0.1)',
                            color: ioc.severity === 'High' || ioc.severity === 'Critical' ? 'var(--color-red)' : 'var(--color-alert-amber)',
                            fontWeight: 'bold'
                          }}>
                            {ioc.severity}
                          </span>
                        </td>
                        <td style={{ padding: '16px 16px 16px 0', fontSize: '13px' }}>{ioc.source}</td>
                        <td style={{ padding: '16px 0', fontSize: '13px', color: 'var(--color-warm-neutral-gray)' }}>{ioc.seenAt}</td>
                      </tr>
                    ))
                  )}
                </tbody>
              </table>
            </div>
          </div>
        </div>

        {/* Right Column */}
        <div className="threat-landscape-panel" style={{ padding: '24px', display: 'flex', flexDirection: 'column', gap: '24px' }}>
          <div className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)', borderBottom: '1px solid var(--color-graphite)', paddingBottom: '12px' }}>
            INTELLIGENCE FEEDS
          </div>
          
          <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
                <Activity size={16} color="var(--color-controlled-cyan)" />
                <span style={{ fontSize: '14px' }}>IBM X-Force</span>
              </div>
              <span className="mono" style={{ fontSize: '11px', color: 'var(--color-controlled-cyan)' }}>SYNCED</span>
            </div>
            
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
                <Activity size={16} color="var(--color-controlled-cyan)" />
                <span style={{ fontSize: '14px' }}>CrowdStrike CTI</span>
              </div>
              <span className="mono" style={{ fontSize: '11px', color: 'var(--color-controlled-cyan)' }}>SYNCED</span>
            </div>
            
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
                <ShieldAlert size={16} color="var(--color-alert-amber)" />
                <span style={{ fontSize: '14px' }}>CISA Known Exploits</span>
              </div>
              <span className="mono" style={{ fontSize: '11px', color: 'var(--color-alert-amber)' }}>LAGGING</span>
            </div>
          </div>
        </div>

      </div>
    </div>
  );
};
