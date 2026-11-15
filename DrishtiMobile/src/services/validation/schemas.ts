import { z } from 'zod';

export const RiskLevelSchema = z.enum(['Low', 'Medium', 'High', 'Critical']);

export const DecisionStatusSchema = z.enum(['pending', 'investigating', 'approved', 'rejected', 'resolved']);

export const EvidenceItemSchema = z.object({
  id: z.string(),
  source: z.string(),
  timestamp: z.string(),
  field: z.string().optional(),
  observedValue: z.union([z.string(), z.number()]).optional(),
  significance: z.string(),
});

export const RecommendationSchema = z.object({
  action: z.string(),
  rationale: z.string(),
  urgency: z.enum(['low', 'medium', 'high', 'critical']).optional(),
});

export const SecurityDecisionRecordSchema = z.object({
  id: z.string(),
  timestamp: z.string(),

  threat: z.object({
    isMalicious: z.boolean(),
    classification: z.string(),
    riskLevel: RiskLevelSchema,
    riskScore: z.number(),
    confidence: z.number(),
  }),

  context: z.object({
    source: z.string().optional(),
    destination: z.string().optional(),
    affectedEntity: z.string().optional(),
    protocol: z.string().optional(),
    relatedEvents: z.array(z.string()).optional(),
  }),

  evidence: z.array(EvidenceItemSchema),

  explanation: z.object({
    summary: z.string(),
    factors: z.array(z.string()),
    uncertainty: z.string().optional(),
  }),

  recommendation: RecommendationSchema.optional(),

  decision: z.object({
    status: DecisionStatusSchema,
    actor: z.string().optional(),
    timestamp: z.string().optional(),
    note: z.string().optional(),
  }),

  model: z.object({
    name: z.string().optional(),
    version: z.string(),
  }),

  raw_log_id: z.string().optional(),
});

export type SecurityDecisionRecordDTO = z.infer<typeof SecurityDecisionRecordSchema>;
