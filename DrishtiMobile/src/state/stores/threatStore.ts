import { create } from 'zustand';
import { SecurityDecisionRecord } from '../../types/domain';
import { PollingThreatStream } from '../../services/api/ThreatStream';
import { ThreatApiAdapter } from '../../services/api/adapters';

type ConnectionState = 'LIVE' | 'STALE' | 'DEGRADED' | 'OFFLINE' | 'ERROR';

interface ThreatState {
  incidents: SecurityDecisionRecord[];
  logs: any[];
  systemStatus: any;
  connectionState: ConnectionState;
  isLoading: boolean;
  error: string | null;
  
  // Actions
  startStream: () => void;
  stopStream: () => void;
  updateDecision: (incidentId: string, status: string) => void;
  startDemo: (scenario: string, rate?: number) => void;
  stopDemo: () => void;
}

let streamInstance: PollingThreatStream | null = null;

export const useThreatStore = create<ThreatState>((set, get) => ({
  incidents: [],
  logs: [],
  systemStatus: {},
  connectionState: 'OFFLINE',
  isLoading: true,
  error: null,

  startStream: () => {
    if (streamInstance) return;

    set({ isLoading: true, error: null });

    streamInstance = new PollingThreatStream(
      2000, // poll every 2 seconds for live demo feel
      (incidents, logs, systemStatus) => {
        set({ 
          incidents, 
          logs,
          systemStatus,
          connectionState: 'LIVE', 
          isLoading: false, 
          error: null 
        });
      },
      (error) => {
        const isStale = get().incidents.length > 0;
        set({
          connectionState: isStale ? 'STALE' : 'ERROR',
          error: error.message,
          isLoading: false,
        });
      }
    );

    streamInstance.start();
  },

  stopStream: () => {
    if (streamInstance) {
      streamInstance.stop();
      streamInstance = null;
    }
    set({ connectionState: 'OFFLINE' });
  },

  updateDecision: (incidentId, status) => {
    // Optimistic UI update
    set((state) => ({
      incidents: state.incidents.map((inc) =>
        inc.id === incidentId
          ? { ...inc, decision: { ...inc.decision, status: status as any } }
          : inc
      ),
    }));
  },
  
  startDemo: (scenario, rate = 2) => {
    ThreatApiAdapter.startDemo(scenario, rate);
  },
  
  stopDemo: () => {
    ThreatApiAdapter.stopDemo();
  }
}));
