import React, { useEffect } from 'react';
import { Outlet } from 'react-router-dom';
import { Sidebar } from './Sidebar';
import { TopBar } from './TopBar';
import { useThreatStore } from '@shared/state/stores/threatStore';
import './layout.css';

export const DrishtiShell = () => {
  const { startStream, stopStream } = useThreatStore();

  useEffect(() => {
    startStream();
    return () => stopStream();
  }, [startStream, stopStream]);

  return (
    <div className="drishti-app-container">
      <Sidebar />
      <div className="drishti-main-wrapper">
        <TopBar />
        <main className="drishti-workspace">
          <Outlet />
        </main>
      </div>
    </div>
  );
};
