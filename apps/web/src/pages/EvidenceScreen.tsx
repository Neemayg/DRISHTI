import React, { useMemo } from 'react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import { Database, Download, ExternalLink } from 'lucide-react';
import type { EvidenceItem } from '@shared/types/domain';
import './overview.css';

export const EvidenceScreen = () => {
  const { incidents } = useThreatStore();

  const allEvidence = useMemo(() => {
    // Flat map all evidence from all active incidents
    const evidenceList: Array<{ incidentId: string, timestamp: string, item: EvidenceItem }> = [];
    incidents.forEach(inc => {
      inc.evidence.forEach(ev => {
        evidenceList.push({
          incidentId: inc.id,
          timestamp: inc.timestamp,
          item: ev
        });
      });
    });
    // Sort descending by timestamp
    return evidenceList.sort((a, b) => new Date(b.timestamp).getTime() - new Date(a.timestamp).getTime());
  }, [incidents]);

  return (
    <div className="overview-container">
      <div className="overview-header">
        <div>
          <div className="eyebrow mono">FORENSICS</div>
          <h1 className="page-title">EVIDENCE COLLECTION</h1>
          <p className="page-subtitle">Centralized repository of telemetry artifacts collected during incident triage.</p>
        </div>
        <button 
          className="mono" 
          style={{ 
            display: 'flex', alignItems: 'center', gap: '8px',
            backgroundColor: 'transparent', 
            color: 'var(--color-warm-white)', 
            padding: '10px 20px', 
            border: '1px solid var(--color-graphite)', 
            borderRadius: '4px',
            cursor: 'pointer',
            transition: 'all 0.2s'
          }}
          onMouseOver={(e) => e.currentTarget.style.backgroundColor = 'rgba(255,255,255,0.05)'}
          onMouseOut={(e) => e.currentTarget.style.backgroundColor = 'transparent'}
        >
          <Download size={16} />
          EXPORT EVIDENCE BAG
        </button>
      </div>

      <div className="threat-landscape-panel" style={{ flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0 }}>
        <div className="panel-header" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
            <Database size={20} color="var(--color-controlled-cyan)" />
            <h2 className="panel-title">FORENSIC LEDGER</h2>
          </div>
          <div className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)' }}>
            {allEvidence.length} ARTIFACTS
          </div>
        </div>
        
        <div style={{ flex: 1, padding: '24px', overflowY: 'auto' }}>
          <table style={{ width: '100%', borderCollapse: 'collapse', textAlign: 'left' }}>
            <thead>
              <tr className="mono" style={{ fontSize: '11px', color: 'var(--color-warm-neutral-gray)', borderBottom: '1px solid var(--color-graphite)' }}>
                <th style={{ paddingBottom: '12px', paddingRight: '16px', width: '20%' }}>TIMESTAMP</th>
                <th style={{ paddingBottom: '12px', paddingRight: '16px', width: '15%' }}>INCIDENT REF</th>
                <th style={{ paddingBottom: '12px', paddingRight: '16px', width: '20%' }}>FIELD</th>
                <th style={{ paddingBottom: '12px', paddingRight: '16px', width: '20%' }}>OBSERVED VALUE</th>
                <th style={{ paddingBottom: '12px', width: '25%' }}>SIGNIFICANCE</th>
              </tr>
            </thead>
            <tbody>
              {allEvidence.length === 0 ? (
                <tr>
                  <td colSpan={5} style={{ padding: '48px 0', textAlign: 'center', color: 'var(--color-warm-neutral-gray)' }}>
                    No forensic evidence collected in the current session.
                  </td>
                </tr>
              ) : (
                allEvidence.map((row, idx) => (
                  <tr key={idx} style={{ borderBottom: '1px solid rgba(255,255,255,0.02)' }}>
                    <td style={{ padding: '16px 16px 16px 0', fontSize: '13px', color: 'var(--color-warm-neutral-gray)' }}>
                      {new Date(row.timestamp).toLocaleString()}
                    </td>
                    <td className="mono" style={{ padding: '16px 16px 16px 0', fontSize: '13px' }}>
                      <div style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--color-controlled-cyan)' }}>
                        <ExternalLink size={14} />
                        INC-{row.incidentId.slice(0, 6)}
                      </div>
                    </td>
                    <td className="mono" style={{ padding: '16px 16px 16px 0', fontSize: '13px', color: 'var(--color-warm-white)' }}>
                      {row.item.field || 'N/A'}
                    </td>
                    <td className="mono" style={{ padding: '16px 16px 16px 0', fontSize: '13px', color: 'var(--color-warm-white)' }}>
                      {row.item.observedValue || 'N/A'}
                    </td>
                    <td style={{ padding: '16px 0', fontSize: '13px', color: 'var(--color-warm-neutral-gray)' }}>
                      {row.item.significance}
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};
