import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import Animated, { FadeInDown } from 'react-native-reanimated';
import { palette } from '../../theme/tokens/colors';
import { EvidenceItem } from '../../types/domain';

interface EvidenceChainProps {
  evidence: EvidenceItem[];
}

export const EvidenceChain: React.FC<EvidenceChainProps> = ({ evidence }) => {
  return (
    <View style={styles.container}>
      <Text style={styles.sectionTitle}>SUPPORTING EVIDENCE</Text>
      {evidence.map((item, index) => (
        <Animated.View 
          key={item.id} 
          style={styles.itemContainer}
          entering={FadeInDown.delay(index * 200).springify().damping(15)}
        >
          <View style={styles.timelineCol}>
            <View style={styles.dot} />
            {index !== evidence.length - 1 && <View style={styles.line} />}
          </View>
          <View style={styles.contentCol}>
            <Text style={styles.timestamp}>
              {new Date(item.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
            </Text>
            <View style={styles.factCard}>
              <Text style={styles.sourceLabel}>{item.source.toUpperCase()}</Text>
              <Text style={styles.observedValue}>
                {item.field}: {item.observedValue}
              </Text>
              <Text style={styles.significanceTitle}>WHY IT MATTERS</Text>
              <Text style={styles.significance}>{item.significance}</Text>
            </View>
          </View>
        </Animated.View>
      ))}
    </View>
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
    marginBottom: 24,
  },
  itemContainer: {
    flexDirection: 'row',
  },
  timelineCol: {
    width: 24,
    alignItems: 'center',
  },
  dot: {
    width: 10,
    height: 10,
    borderRadius: 5,
    backgroundColor: palette.electricBlue,
    marginTop: 4,
  },
  line: {
    width: 2,
    flex: 1,
    backgroundColor: palette.graphite,
    marginVertical: 4,
  },
  contentCol: {
    flex: 1,
    paddingBottom: 24,
  },
  timestamp: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    letterSpacing: 1,
    marginBottom: 8,
  },
  factCard: {
    backgroundColor: palette.deepCharcoal,
    borderRadius: 8,
    padding: 16,
    borderWidth: 1,
    borderColor: palette.graphite,
  },
  sourceLabel: {
    color: palette.warmNeutralGray,
    fontSize: 10,
    letterSpacing: 1,
    marginBottom: 8,
  },
  observedValue: {
    color: palette.warmWhite,
    fontSize: 14,
    fontWeight: '600',
    marginBottom: 16,
  },
  significanceTitle: {
    color: palette.electricBlue,
    fontSize: 10,
    fontWeight: 'bold',
    letterSpacing: 1,
    marginBottom: 4,
  },
  significance: {
    color: palette.warmWhite,
    fontSize: 14,
    lineHeight: 20,
  },
});
