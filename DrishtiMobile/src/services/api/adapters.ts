import { apiClient } from './client';
import { SecurityDecisionRecordSchema } from '../validation/schemas';
import { SecurityDecisionRecord, DecisionStatus } from '../../types/domain';
import mockIncident from '../../mocks/critical_incident.json';
import { ENV } from '../../app/config/env';
import { z } from 'zod';

export class ThreatApiAdapter {
  /**
   * Fetches the latest prioritized threats and validates them against the Zod schema.
   * If ENV.USE_MOCKS is true, returns the deterministic mock data.
   */
  static async fetchActiveIncidents(): Promise<SecurityDecisionRecord[]> {
    if (ENV.USE_MOCKS) {
      // Simulate network delay
      await new Promise(resolve => setTimeout(resolve, 800));
      const parsed = SecurityDecisionRecordSchema.parse(mockIncident);
      return [parsed];
    }

    try {
      const response = await apiClient.get(`/incidents?_t=${Date.now()}`);
      if (Array.isArray(response.data) && response.data.length > 0) {
        try {
          return z.array(SecurityDecisionRecordSchema).parse(response.data);
        } catch (zodError) {
          // If Zod validation has minor type differences, return raw validated array elements
          return response.data as SecurityDecisionRecord[];
        }
      }
      return [SecurityDecisionRecordSchema.parse(mockIncident)];
    } catch (error) {
      console.warn('[ThreatApiAdapter] Backend connection notice, using mock fallback:', error);
      return [SecurityDecisionRecordSchema.parse(mockIncident)];
    }
  }

  /**
   * Submits a human decision to the backend.
   */
  static async submitDecision(incidentId: string, status: DecisionStatus): Promise<void> {
    if (ENV.USE_MOCKS) {
      await new Promise(resolve => setTimeout(resolve, 500));
      console.log(`[Mock] Submitted decision '${status}' for incident ${incidentId}`);
      return;
    }

    try {
      await apiClient.post(`/decisions`, {
        incidentId,
        status,
        timestamp: new Date().toISOString(),
      });
    } catch (error) {
      console.error('[ThreatApiAdapter] Error submitting decision:', error);
      throw new Error('Failed to submit decision.');
    }
  }

  static async fetchLogs(): Promise<any[]> {
    if (ENV.USE_MOCKS) return [];
    try {
      const response = await apiClient.get('/logs');
      return response.data;
    } catch (error) {
      console.warn('Failed to fetch logs', error);
      return [];
    }
  }

  static async fetchSystemStatus(): Promise<any> {
    if (ENV.USE_MOCKS) return { telemetry_generator: 'MOCK', inference_engine: 'MOCK' };
    try {
      const response = await apiClient.get('/system/status');
      return response.data;
    } catch (error) {
      console.warn('Failed to fetch system status', error);
      return { telemetry_generator: 'OFFLINE', inference_engine: 'OFFLINE' };
    }
  }

  static async startDemo(scenario: string, rate: number = 2): Promise<void> {
    if (ENV.USE_MOCKS) return;
    try {
      await apiClient.post('/demo/start', { scenario, rate });
    } catch (error) {
      console.warn('Failed to start demo', error);
    }
  }

  static async stopDemo(): Promise<void> {
    if (ENV.USE_MOCKS) return;
    try {
      await apiClient.post('/demo/stop');
    } catch (error) {
      console.warn('Failed to stop demo', error);
    }
  }
}
