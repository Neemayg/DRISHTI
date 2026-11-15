import React from 'react';
import { NavLink } from 'react-router-dom';
import { Shield, Activity, List, Layers, ShieldAlert, GitMerge, FileText, Settings } from 'lucide-react';
import clsx from 'clsx';
import './layout.css';

export const Sidebar = () => {
  return (
    <aside className="drishti-sidebar">
      <div className="sidebar-brand">
        <Shield className="brand-icon text-cyan" size={24} />
        <span className="brand-name">DRISHTI</span>
      </div>

      <nav className="sidebar-nav">
        <div className="nav-group">
          <NavLink to="/overview" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <Activity size={18} />
            <span>Overview</span>
          </NavLink>
          <NavLink to="/incidents" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <ShieldAlert size={18} />
            <span>Incidents</span>
          </NavLink>
          <NavLink to="/threat-intelligence" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <Layers size={18} />
            <span>Threat Intelligence</span>
          </NavLink>
          <NavLink to="/evidence" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <FileText size={18} />
            <span>Evidence</span>
          </NavLink>
        </div>

        <div className="nav-group-label">SYSTEM</div>
        <div className="nav-group">
          <NavLink to="/telemetry" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <List size={18} />
            <span>Telemetry</span>
          </NavLink>
          <NavLink to="/integrations" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <GitMerge size={18} />
            <span>Integrations</span>
          </NavLink>
          <NavLink to="/settings" className={({ isActive }) => clsx('nav-item', isActive && 'active')}>
            <Settings size={18} />
            <span>Settings</span>
          </NavLink>
        </div>
      </nav>
    </aside>
  );
};
