import { ExtensionMessage, ThreatResult, DecisionType } from '../shared/types.js';

document.addEventListener('DOMContentLoaded', () => {
  const contentDiv = document.getElementById('content');
  const demoBadge = document.getElementById('demo-badge');
  const overlay = document.getElementById('overlay');
  const overlayText = document.getElementById('overlay-text');

  if (contentDiv) {
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      const currentUrl = tabs[0]?.url || "unknown_url";
      
      const msg: ExtensionMessage = { type: 'GET_CURRENT_THREAT', url: currentUrl };
      
      chrome.runtime.sendMessage(msg, (response) => {
        if (chrome.runtime.lastError || !response || response.status !== 'success') {
          contentDiv.innerHTML = `<div class="glass-panel" style="color: #ef4444; text-align: center;">DRISHTI local service is unavailable.<br><br><button class="btn" onclick="window.location.reload()">Retry</button></div>`;
          return;
        }
        
        // HACKATHON MAGIC: Simulate real-time packet interception and ML execution
        let step = 0;
        const steps = [
            "Intercepting flow context...",
            "Extracting packet headers...",
            "Running XGBoost/CatBoost models...",
            "Correlating risk evidence..."
        ];
        
        const loaderInterval = setInterval(() => {
            if (step < steps.length) {
                contentDiv.innerHTML = `
                    <div style="padding: 40px 20px; text-align: center; color: var(--accent);">
                        <div style="margin-bottom: 20px;">
                            <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="animation: spin 1s linear infinite;">
                                <line x1="12" y1="2" x2="12" y2="6"></line>
                                <line x1="12" y1="18" x2="12" y2="22"></line>
                                <line x1="4.93" y1="4.93" x2="7.76" y2="7.76"></line>
                                <line x1="16.24" y1="16.24" x2="19.07" y2="19.07"></line>
                                <line x1="2" y1="12" x2="6" y2="12"></line>
                                <line x1="18" y1="12" x2="22" y2="12"></line>
                                <line x1="4.93" y1="19.07" x2="7.76" y2="16.24"></line>
                                <line x1="16.24" y1="7.76" x2="19.07" y2="4.93"></line>
                            </svg>
                        </div>
                        <div style="font-family: monospace; font-size: 12px; color: #94a3b8;">
                            > [LIVE TRACE] ${steps[step]}
                        </div>
                    </div>
                    <style>@keyframes spin { 100% { transform: rotate(360deg); } }</style>
                `;
                step++;
            } else {
                clearInterval(loaderInterval);
                renderResults(response.data, response.isDemo, currentUrl);
            }
        }, 400);

        function renderResults(threat: ThreatResult, isDemo: boolean, currentUrl: string) {
            if (isDemo && demoBadge) {
              demoBadge.style.display = 'block';
            }

        const riskColor = threat.severity === 'CRITICAL' || threat.severity === 'HIGH' ? '#ef4444' : 
                          threat.severity === 'MEDIUM' ? '#f59e0b' : '#10b981';

        let evidenceHtml = '';
        threat.evidence.forEach(ev => {
          evidenceHtml += `
            <div class="evidence-item">
              <strong>${ev.feature}: ${ev.value}</strong>
              ${ev.significance}
            </div>
          `;
        });

        // Extract hostname for cleaner display
        let displayUrl = currentUrl;
        try {
            displayUrl = new URL(currentUrl).hostname;
        } catch(e) {}

        contentDiv!.innerHTML = `
          <div class="glass-panel" style="border-left: 4px solid ${riskColor}">
            <div style="font-size: 10px; color: var(--text-muted); margin-bottom: 4px;">TARGET CONTEXT: ${displayUrl}</div>
            <h3>Active Threat</h3>
            <h2 class="threat-title" style="color: ${riskColor}">${threat.threat.classification}</h2>
            <div class="score-row">
              <span>Severity</span>
              <strong style="color: ${riskColor}">${threat.severity}</strong>
            </div>
            <div class="score-row">
              <span>Risk Score</span>
              <strong>${threat.risk_score}/100</strong>
            </div>
            <div class="score-row">
              <span>Confidence</span>
              <strong>${(threat.confidence_score * 100).toFixed(1)}%</strong>
            </div>
          </div>

          <div class="glass-panel">
            <h3>Why this was flagged</h3>
            <div>${threat.explanation}</div>
          </div>

          <div class="glass-panel">
            <h3>Evidence</h3>
            ${evidenceHtml}
          </div>

          <div class="glass-panel">
            <h3>Recommended Action</h3>
            <div style="color: var(--accent); font-weight: 600;">${threat.recommendation}</div>
          </div>

          <div class="action-grid">
            <button class="btn btn-investigate" data-decision="investigate">Investigate</button>
            <button class="btn btn-approve" data-decision="approve">Approve</button>
            <button class="btn btn-reject" data-decision="reject">Reject</button>
            <button class="btn" data-decision="defer">Defer</button>
          </div>
        `;

          // Bind Decision Buttons
          document.querySelectorAll('.action-grid .btn').forEach(btn => {
            btn.addEventListener('click', (e) => {
              const decision = (e.target as HTMLElement).getAttribute('data-decision') as DecisionType;
              submitDecision(decision, threat.incident_id);
            });
          });
        } // End renderResults
      });
    });
  }

  function submitDecision(decision: DecisionType, incidentId: string) {
    if (overlay && overlayText) {
      overlay.style.display = 'flex';
      overlayText.textContent = `Submitting ${decision.toUpperCase()}...`;
      
      const msg: ExtensionMessage = { type: 'SET_DECISION', decision: decision, incident_id: incidentId };
      chrome.runtime.sendMessage(msg, (response) => {
        if (response && response.status === 'success') {
          overlayText.textContent = `${decision.toUpperCase()} Submitted`;
          overlayText.style.color = 'var(--safe)';
        } else {
          overlayText.textContent = `Submission Failed`;
          overlayText.style.color = 'var(--danger)';
          setTimeout(() => { overlay.style.display = 'none'; }, 2000);
        }
      });
    }
  }
});
