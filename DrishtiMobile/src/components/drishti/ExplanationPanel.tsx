import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import Animated, { FadeIn, FadeInUp } from 'react-native-reanimated';
import { palette } from '../../theme/tokens/colors';
import { SecurityDecisionRecord } from '../../types/domain';

interface ExplanationPanelProps {
  explanation: SecurityDecisionRecord['explanation'];
}

export const ExplanationPanel: React.FC<ExplanationPanelProps> = ({ explanation }) => {
  return (
    <Animated.View style={styles.container} entering={FadeInUp.delay(600).springify()}>
      <Text style={styles.sectionTitle}>EXPLANATION</Text>
      <View style={styles.panel}>
        <Text style={styles.summary}>{explanation.summary}</Text>
        
        <View style={styles.factorsList}>
          {explanation.factors.map((factor, index) => (
            <Animated.View 
              key={index} 
              style={styles.factorRow}
              entering={FadeIn.delay(800 + (index * 150))}
            >
              <Text style={styles.bullet}>•</Text>
              <Text style={styles.factor}>{factor}</Text>
            </Animated.View>
          ))}
        </View>

        {explanation.uncertainty && (
          <View style={styles.uncertaintyBox}>
            <Text style={styles.uncertaintyLabel}>UNCERTAINTY</Text>
            <Text style={styles.uncertaintyText}>{explanation.uncertainty}</Text>
          </View>
        )}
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
  panel: {
    backgroundColor: palette.graphite + '50',
    borderRadius: 8,
    padding: 16,
    borderLeftWidth: 3,
    borderLeftColor: palette.controlledCyan,
  },
  summary: {
    color: palette.warmWhite,
    fontSize: 16,
    lineHeight: 24,
    marginBottom: 16,
  },
  factorsList: {
    marginBottom: 16,
  },
  factorRow: {
    flexDirection: 'row',
    marginBottom: 8,
  },
  bullet: {
    color: palette.electricBlue,
    fontSize: 14,
    marginRight: 8,
  },
  factor: {
    color: palette.warmNeutralGray,
    fontSize: 14,
    flex: 1,
    lineHeight: 20,
  },
  uncertaintyBox: {
    marginTop: 8,
    paddingTop: 16,
    borderTopWidth: 1,
    borderTopColor: palette.graphite,
  },
  uncertaintyLabel: {
    color: palette.amber,
    fontSize: 10,
    fontWeight: 'bold',
    letterSpacing: 1,
    marginBottom: 4,
  },
  uncertaintyText: {
    color: palette.warmWhite,
    fontSize: 14,
    fontStyle: 'italic',
  },
});
