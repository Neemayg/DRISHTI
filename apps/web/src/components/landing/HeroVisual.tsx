import React, { useEffect, useState } from 'react';
import './landing.css';
import { Target, Activity } from 'lucide-react';
import clsx from 'clsx';

export const HeroVisual = () => {
  const [focused, setFocused] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => {
      setFocused(true);
    }, 2000);
    return () => clearTimeout(timer);
  }, []);

  return (
    <div className="hero-visual-container">
      <div className={clsx('signal-field', focused && 'focused')}>
        {/* Abstract signals */}
        <div className="signal s1"></div>
        <div className="signal s2"></div>
        <div className="signal s3"></div>
        <div className="signal s4 noise"></div>
        <div className="signal s5 noise"></div>
        <div className="signal s6 noise"></div>
        <div className="signal s7 noise"></div>
        
        <div className="network-path path-1"></div>
        <div className="network-path path-2"></div>

        <div className="threat-node">
          <div className="optical-focus-ring"></div>
          <Target size={24} className="target-icon" />
          
          {focused && (
            <div className="threat-details fade-in">
              <div className="threat-id mono">INC-0427</div>
              <div className="threat-title">CREDENTIAL ATTACK</div>
              
              <div className="threat-metrics">
                <div className="metric">
                  <span className="metric-label">RISK</span>
                  <span className="metric-value text-red">91</span>
                </div>
                <div className="metric">
                  <span className="metric-label">CONFIDENCE</span>
                  <span className="metric-value">94%</span>
                </div>
              </div>

              <div className="threat-evidence">
                <Activity size={12} />
                <span>3 CORRELATED SIGNALS</span>
              </div>

              <div className="threat-recommendation">
                <div className="rec-label mono">RECOMMENDATION</div>
                <div className="rec-text">Investigate session and rotate credentials if compromise is confirmed.</div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
