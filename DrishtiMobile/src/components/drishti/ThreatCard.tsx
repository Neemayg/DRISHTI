import React from 'react';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';
import { SecurityDecisionRecord } from '../../types/domain';
import { palette } from '../../theme/tokens/colors';
import { ThreatBadge } from './ThreatBadge';

interface ThreatCardProps {
  record: SecurityDecisionRecord;
  onPress: () => void;
}

export const ThreatCard: React.FC<ThreatCardProps> = ({ record, onPress }) => {
  return (
    <TouchableOpacity style={styles.card} onPress={onPress} activeOpacity={0.8}>
      <View style={styles.header}>
        <ThreatBadge level={record.threat.riskLevel} />
        <Text style={styles.confidence}>{Math.round(record.threat.confidence * 100)}% Confidence</Text>
      </View>
      
      <Text style={styles.title}>{record.threat.classification}</Text>
      
      <View style={styles.statsContainer}>
        <View style={styles.statBox}>
          <Text style={styles.statLabel}>Risk Score</Text>
          <Text style={[styles.statValue, { color: record.threat.riskScore > 80 ? palette.red : palette.warmWhite }]}>
            {record.threat.riskScore}
          </Text>
        </View>
        <View style={styles.statBox}>
          <Text style={styles.statLabel}>Signals</Text>
          <Text style={styles.statValue}>{record.evidence.length}</Text>
        </View>
      </View>

      <Text style={styles.summary} numberOfLines={2}>
        {record.explanation.summary}
      </Text>
      
      {record.recommendation && (
        <View style={styles.recommendationBox}>
          <Text style={styles.recommendationLabel}>DRISHTI RECOMMENDS</Text>
          <Text style={styles.recommendationText}>{record.recommendation.action}</Text>
        </View>
      )}
    </TouchableOpacity>
  );
};

const styles = StyleSheet.create({
  card: {
    backgroundColor: palette.deepCharcoal,
    borderRadius: 12,
    padding: 16,
    borderWidth: 1,
    borderColor: palette.graphite,
    marginBottom: 16,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: 12,
  },
  title: {
    color: palette.warmWhite,
    fontSize: 20,
    fontWeight: 'bold',
    letterSpacing: 1,
    marginBottom: 16,
  },
  confidence: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    fontWeight: '600',
  },
  statsContainer: {
    flexDirection: 'row',
    marginBottom: 16,
  },
  statBox: {
    marginRight: 24,
  },
  statLabel: {
    color: palette.warmNeutralGray,
    fontSize: 10,
    textTransform: 'uppercase',
    letterSpacing: 1,
    marginBottom: 4,
  },
  statValue: {
    color: palette.warmWhite,
    fontSize: 18,
    fontWeight: 'bold',
  },
  summary: {
    color: palette.warmNeutralGray,
    fontSize: 14,
    lineHeight: 20,
    marginBottom: 16,
  },
  recommendationBox: {
    backgroundColor: palette.obsidian,
    padding: 12,
    borderRadius: 8,
    borderLeftWidth: 3,
    borderLeftColor: palette.controlledCyan,
  },
  recommendationLabel: {
    color: palette.controlledCyan,
    fontSize: 10,
    fontWeight: 'bold',
    letterSpacing: 1,
    marginBottom: 4,
  },
  recommendationText: {
    color: palette.warmWhite,
    fontSize: 14,
  },
});
