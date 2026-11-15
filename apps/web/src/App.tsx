import React from 'react';
import { BrowserRouter, Routes, Route } from 'react-router-dom';
import { DrishtiShell } from './components/layout/DrishtiShell';
import { LandingPage } from './pages/LandingPage';
import { OverviewScreen } from './pages/OverviewScreen';
import { TelemetryScreen } from './pages/TelemetryScreen';
import { InvestigationScreen } from './pages/InvestigationScreen';
import { IncidentsScreen } from './pages/IncidentsScreen';
import { PlaceholderScreen } from './pages/PlaceholderScreen';
import { ThreatIntelligenceScreen } from './pages/ThreatIntelligenceScreen';
import { EvidenceScreen } from './pages/EvidenceScreen';
import { IntegrationsScreen } from './pages/IntegrationsScreen';
import { SettingsScreen } from './pages/SettingsScreen';

function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<LandingPage />} />
        
        <Route element={<DrishtiShell />}>
          <Route path="/overview" element={<OverviewScreen />} />
          <Route path="/incidents" element={<IncidentsScreen />} />
          <Route path="/incidents/:id" element={<InvestigationScreen />} />
          <Route path="/threat-intelligence" element={<ThreatIntelligenceScreen />} />
          <Route path="/evidence" element={<EvidenceScreen />} />
          <Route path="/telemetry" element={<TelemetryScreen />} />
          <Route path="/integrations" element={<IntegrationsScreen />} />
          <Route path="/settings" element={<SettingsScreen />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}

export default App;
