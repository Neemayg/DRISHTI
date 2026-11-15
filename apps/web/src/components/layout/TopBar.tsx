import React from 'react';
import './layout.css';
import { Search, Bell, Circle } from 'lucide-react';
import { useThreatStore } from '@shared/state/stores/threatStore';
import clsx from 'clsx';

export const TopBar = () => {
  const { connectionState } = useThreatStore();

  return (
    <header className="drishti-topbar">
      <div className="topbar-search">
        <Search size={18} className="search-icon" />
        <input type="text" placeholder="Search incidents, IPs, or signatures..." className="search-input" />
      </div>

      <div className="topbar-actions">
        <div className="status-indicator">
          <Circle size={10} className={clsx('status-dot', connectionState === 'LIVE' ? 'text-cyan' : 'text-red')} fill="currentColor" />
          <span className="status-text mono">OBSERVATION {connectionState}</span>
        </div>
        <button className="icon-button">
          <Bell size={18} />
        </button>
        <div className="operator-profile">
          <span>OP</span>
        </div>
      </div>
    </header>
  );
};
