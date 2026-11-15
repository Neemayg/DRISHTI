import React, { useState, useEffect } from 'react';
import './landing.css';
import { Shield } from 'lucide-react';

const BOOT_STEPS = [
  "INITIALIZING DRISHTI",
  "SECURITY INTELLIGENCE ENGINE .... READY",
  "TELEMETRY PIPELINE ............... READY",
  "THREAT DETECTION ................. READY",
  "CONTEXT ENGINE ................... READY",
  "RISK ENGINE ...................... READY",
  "EVIDENCE LAYER ................... READY",
  "DECISION ENGINE .................. READY",
  "SYSTEM STATUS .................... OPERATIONAL",
  "BRINGING SECURITY SIGNALS INTO FOCUS..."
];

interface BootloaderProps {
  onComplete: () => void;
}

export const Bootloader: React.FC<BootloaderProps> = ({ onComplete }) => {
  const [stepIndex, setStepIndex] = useState(0);

  useEffect(() => {
    if (stepIndex < BOOT_STEPS.length) {
      const timer = setTimeout(() => {
        setStepIndex(prev => prev + 1);
      }, stepIndex === 0 ? 800 : stepIndex === BOOT_STEPS.length - 1 ? 1500 : 200);
      return () => clearTimeout(timer);
    } else {
      setTimeout(() => onComplete(), 500);
    }
  }, [stepIndex, onComplete]);

  return (
    <div className="bootloader-container">
      <div className="bootloader-geometry">
        <div className="geometry-ring ring-1"></div>
        <div className="geometry-ring ring-2"></div>
        <div className="geometry-ring ring-3"></div>
      </div>
      
      <div className="bootloader-content">
        <Shield size={48} className="bootloader-icon text-cyan" />
        
        <div className="bootloader-terminal mono">
          {BOOT_STEPS.slice(0, stepIndex + 1).map((step, idx) => (
            <div 
              key={idx} 
              className={`boot-step ${idx === stepIndex ? 'active' : ''} ${idx === BOOT_STEPS.length - 1 ? 'final-step text-cyan' : ''}`}
            >
              {step}
            </div>
          ))}
          <span className="cursor" />
        </div>
      </div>
    </div>
  );
};
