import React from 'react';
import { PackageOpen } from 'lucide-react';

interface PlaceholderProps {
  title: string;
}

export const PlaceholderScreen: React.FC<PlaceholderProps> = ({ title }) => {
  return (
    <div style={{ 
      display: 'flex', 
      flexDirection: 'column', 
      alignItems: 'center', 
      justifyContent: 'center', 
      height: '100%',
      color: 'var(--color-warm-neutral-gray)'
    }}>
      <PackageOpen size={48} style={{ marginBottom: '24px', opacity: 0.5 }} />
      <h1 className="mono" style={{ fontSize: '16px', letterSpacing: '2px', marginBottom: '12px', color: 'var(--color-warm-white)' }}>
        {title.toUpperCase()}
      </h1>
      <p style={{ fontSize: '14px', maxWidth: '400px', textAlign: 'center' }}>
        This module is currently being connected to the DRISHTI platform. Full functionality will be available in the upcoming release.
      </p>
    </div>
  );
};
