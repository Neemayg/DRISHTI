import { ThreatApiAdapter } from './adapters';
import { SecurityDecisionRecord } from '../../types/domain';

type ThreatStreamCallback = (incidents: SecurityDecisionRecord[], logs: any[], systemStatus: any) => void;
type ErrorCallback = (error: Error) => void;

export class PollingThreatStream {
  private intervalId: NodeJS.Timeout | null = null;
  private isPolling = false;

  constructor(
    private intervalMs: number = 2000,
    private onData: ThreatStreamCallback,
    private onError: ErrorCallback
  ) {}

  start() {
    if (this.isPolling) return;
    this.isPolling = true;
    this.poll(); // initial fetch
    this.intervalId = setInterval(() => this.poll(), this.intervalMs);
  }

  stop() {
    this.isPolling = false;
    if (this.intervalId) {
      clearInterval(this.intervalId);
      this.intervalId = null;
    }
  }

  private async poll() {
    try {
      const [incidents, logs, status] = await Promise.all([
        ThreatApiAdapter.fetchActiveIncidents(),
        ThreatApiAdapter.fetchLogs(),
        ThreatApiAdapter.fetchSystemStatus()
      ]);
      
      if (this.isPolling) {
        this.onData(incidents, logs, status);
      }
    } catch (error) {
      if (this.isPolling) {
        this.onError(error as Error);
      }
    }
  }
}
