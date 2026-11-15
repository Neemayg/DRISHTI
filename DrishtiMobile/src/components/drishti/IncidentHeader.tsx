import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { palette } from '../../theme/tokens/colors';
import { ThreatBadge } from './ThreatBadge';
import { SecurityDecisionRecord } from '../../types/domain';

interface IncidentHeaderProps {
  record: SecurityDecisionRecord;
}

export const IncidentHeader: React.FC<IncidentHeaderProps> = ({ record }) => {
  return (
    <View style={styles.container}>
      <Text style={styles.incidentId}>{record.id}</Text>
      <Text style={styles.classification}>{record.threat.classification.toUpperCase()}</Text>
      
      <View style={styles.metricsRow}>
        <ThreatBadge level={record.threat.riskLevel} />
        <View style={styles.metric}>
          <Text style={styles.metricLabel}>RISK</Text>
          <Text style={styles.metricValue}>{record.threat.riskScore}</Text>
        </View>
        <View style={styles.metric}>
          <Text style={styles.metricLabel}>CONFIDENCE</Text>
          <Text style={styles.metricValue}>{Math.round(record.threat.confidence * 100)}%</Text>
        </View>
      </View>
      
      <View style={styles.statusRow}>
        <Text style={styles.statusLabel}>STATUS:</Text>
        <Text style={styles.statusValue}>{record.decision.status.toUpperCase()}</Text>
      </View>
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    paddingBottom: 24,
    borderBottomWidth: 1,
    borderBottomColor: palette.graphite,
    marginBottom: 24,
  },
  incidentId: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    letterSpacing: 2,
    marginBottom: 8,
  },
  classification: {
    color: palette.warmWhite,
    fontSize: 24,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 16,
  },
  metricsRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginBottom: 16,
  },
  metric: {
    marginLeft: 24,
  },
  metricLabel: {
    color: palette.warmNeutralGray,
    fontSize: 10,
    letterSpacing: 1,
    marginBottom: 2,
  },
  metricValue: {
    color: palette.warmWhite,
    fontSize: 16,
    fontWeight: 'bold',
  },
  statusRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  statusLabel: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    letterSpacing: 1,
    marginRight: 8,
  },
  statusValue: {
    color: palette.amber,
    fontSize: 12,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
});
