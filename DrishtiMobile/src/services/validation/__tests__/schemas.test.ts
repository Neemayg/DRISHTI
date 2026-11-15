import { SecurityDecisionRecordSchema } from '../schemas';
import mockIncident from '../../../mocks/critical_incident.json';

describe('Zod Schema Validation (Contract Test)', () => {
  it('should successfully validate a well-formed SecurityDecisionRecord', () => {
    const result = SecurityDecisionRecordSchema.safeParse(mockIncident);
    expect(result.success).toBe(true);
  });

  it('should fail validation if required fields are missing', () => {
    const malformed = {
      ...mockIncident,
      threat: undefined, // Missing required field
    };
    const result = SecurityDecisionRecordSchema.safeParse(malformed);
    expect(result.success).toBe(false);
  });

  it('should fail validation if riskLevel is invalid', () => {
    const malformed = {
      ...mockIncident,
      threat: {
        ...mockIncident.threat,
        riskLevel: 'Ultra Critical', // Not in enum
      },
    };
    const result = SecurityDecisionRecordSchema.safeParse(malformed);
    expect(result.success).toBe(false);
  });
});
