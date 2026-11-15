import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Bootloader } from '../components/landing/Bootloader';
import { HeroVisual } from '../components/landing/HeroVisual';
import { Shield } from 'lucide-react';
import '../components/landing/landing.css';

export const LandingPage = () => {
  const [booted, setBooted] = useState(false);
  const navigate = useNavigate();

  if (!booted) {
    return <Bootloader onComplete={() => setBooted(true)} />;
  }

  return (
    <div className="landing-page">
      <header className="landing-header">
        <div className="landing-brand">
          <Shield className="brand-icon text-cyan" size={24} />
          <span className="brand-name">DRISHTI</span>
        </div>
        <nav className="landing-nav mono">
          <a href="#platform">PLATFORM</a>
          <a href="#architecture">ARCHITECTURE</a>
          <a href="#developer">DEVELOPER</a>
        </nav>
        <button 
          className="launch-button mono"
          onClick={() => navigate('/overview')}
        >
          LAUNCH DRISHTI
        </button>
      </header>

      <main className="landing-main">
        <div className="hero-content">
          <h1 className="hero-headline">
            TURN SECURITY SIGNALS<br />INTO DECISIONS.
          </h1>
          <p className="hero-subhead">
            DRISHTI transforms raw security telemetry into contextual, evidence-backed threat intelligence—so teams can see what matters, understand why it matters, and decide what to do next.
          </p>
          
          <div className="hero-actions">
            <button 
              className="primary-cta"
              onClick={() => navigate('/overview')}
            >
              EXPLORE DRISHTI
            </button>
            <button className="secondary-cta">
              VIEW INVESTIGATION
            </button>
          </div>
        </div>

        <div className="hero-visual-wrapper">
          <HeroVisual />
        </div>
      </main>

      <section className="brand-moment">
        <div className="brand-moment-content">
          <h2 className="brand-moment-title">SEE WHAT MATTERS.</h2>
          <p className="brand-moment-text">
            Security environments generate enormous amounts of signals. DRISHTI brings the important ones into focus.
          </p>
          <div className="process-labels mono">
            <span>OBSERVE</span>
            <span className="separator">/</span>
            <span className="text-cyan">FOCUS</span>
            <span className="separator">/</span>
            <span>UNDERSTAND</span>
          </div>
        </div>
      </section>
    </div>
  );
};
