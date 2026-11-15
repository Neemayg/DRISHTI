import React from 'react';
import Animated, { FadeInUp } from 'react-native-reanimated';
import { Text, View, StyleSheet } from 'react-native';
import { palette } from '../../theme/tokens/colors';
import { Recommendation } from '../../types/domain';

interface RecommendationCardProps {
  recommendation?: Recommendation;
}

export const RecommendationCard: React.FC<RecommendationCardProps> = ({ recommendation }) => {
  if (!recommendation) return null;

  return (
    <Animated.View style={styles.container} entering={FadeInUp.delay(1000).springify()}>
      <Text style={styles.sectionTitle}>DRISHTI RECOMMENDS</Text>
      <View style={styles.card}>
        <View style={styles.actionRow}>
          <Text style={styles.actionLabel}>ACTION</Text>
          {recommendation.urgency && (
            <View style={[styles.urgencyBadge, recommendation.urgency === 'critical' && styles.criticalBadge]}>
              <Text style={[styles.urgencyText, recommendation.urgency === 'critical' && styles.criticalText]}>
                {recommendation.urgency.toUpperCase()}
              </Text>
            </View>
          )}
        </View>
        <Text style={styles.action}>{recommendation.action}</Text>
        
        <View style={styles.divider} />
        
        <Text style={styles.rationaleLabel}>RATIONALE</Text>
        <Text style={styles.rationale}>{recommendation.rationale}</Text>
      </View>
    </Animated.View>
  );
};

const styles = StyleSheet.create({
  container: {
    marginBottom: 32,
  },
  sectionTitle: {
    color: palette.controlledCyan,
    fontSize: 12,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 16,
  },
  card: {
    backgroundColor: palette.deepCharcoal,
    borderRadius: 8,
    borderWidth: 1,
    borderColor: palette.controlledCyan + '50',
    padding: 16,
  },
  actionRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: 8,
  },
  actionLabel: {
    color: palette.warmNeutralGray,
    fontSize: 10,
    letterSpacing: 1,
  },
  urgencyBadge: {
    backgroundColor: palette.graphite,
    paddingHorizontal: 8,
    paddingVertical: 2,
    borderRadius: 4,
  },
  criticalBadge: {
    backgroundColor: palette.red + '20',
  },
  urgencyText: {
    color: palette.warmNeutralGray,
    fontSize: 10,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
  criticalText: {
    color: palette.red,
  },
  action: {
    color: palette.warmWhite,
    fontSize: 18,
    fontWeight: 'bold',
    marginBottom: 16,
  },
  divider: {
    height: 1,
    backgroundColor: palette.graphite,
    marginBottom: 16,
  },
  rationaleLabel: {
    color: palette.warmNeutralGray,
    fontSize: 10,
    letterSpacing: 1,
    marginBottom: 8,
  },
  rationale: {
    color: palette.warmWhite,
    fontSize: 14,
    lineHeight: 20,
  },
});
