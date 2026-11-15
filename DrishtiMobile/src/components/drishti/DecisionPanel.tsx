import React, { useState } from 'react';
import Animated, { FadeInUp } from 'react-native-reanimated';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';
import { palette } from '../../theme/tokens/colors';
import { DecisionStatus } from '../../types/domain';

interface DecisionPanelProps {
  initialStatus: DecisionStatus;
  onDecision: (decision: DecisionStatus) => void;
}

export const DecisionPanel: React.FC<DecisionPanelProps> = ({ initialStatus, onDecision }) => {
  const [status, setStatus] = useState<DecisionStatus>(initialStatus);

  const handleAction = (newStatus: DecisionStatus) => {
    setStatus(newStatus);
    onDecision(newStatus);
  };

  if (status !== 'pending') {
    return (
      <Animated.View style={styles.historyContainer} entering={FadeInUp}>
        <Text style={styles.historyTitle}>DECISION RECORD</Text>
        <View style={styles.historyCard}>
          <Text style={[styles.historyStatus, 
            status === 'approved' ? { color: palette.emerald } : 
            status === 'rejected' ? { color: palette.red } : 
            { color: palette.amber }
          ]}>
            {status.toUpperCase()}
          </Text>
          <Text style={styles.historyActor}>By: Security Operator</Text>
          <Text style={styles.historyTime}>{new Date().toLocaleTimeString()}</Text>
        </View>
      </Animated.View>
    );
  }

  return (
    <Animated.View style={styles.container} entering={FadeInUp.delay(1200).springify()}>
      <Text style={styles.sectionTitle}>HUMAN DECISION REQUIRED</Text>
      
      <TouchableOpacity 
        style={[styles.button, styles.approveButton]} 
        onPress={() => handleAction('approved')}
      >
        <Text style={styles.approveButtonText}>APPROVE RECOMMENDATION</Text>
      </TouchableOpacity>
      
      <View style={styles.rowButtons}>
        <TouchableOpacity 
          style={[styles.button, styles.secondaryButton]} 
          onPress={() => handleAction('investigating')}
        >
          <Text style={styles.secondaryButtonText}>INVESTIGATE</Text>
        </TouchableOpacity>
        
        <View style={styles.spacer} />

        <TouchableOpacity 
          style={[styles.button, styles.rejectButton]} 
          onPress={() => handleAction('rejected')}
        >
          <Text style={styles.rejectButtonText}>REJECT</Text>
        </TouchableOpacity>
      </View>
    </Animated.View>
  );
};

const styles = StyleSheet.create({
  container: {
    marginBottom: 48,
  },
  sectionTitle: {
    color: palette.amber,
    fontSize: 12,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 16,
    textAlign: 'center',
  },
  button: {
    paddingVertical: 16,
    borderRadius: 8,
    alignItems: 'center',
    justifyContent: 'center',
  },
  approveButton: {
    backgroundColor: palette.emerald,
    marginBottom: 16,
  },
  approveButtonText: {
    color: palette.obsidian,
    fontSize: 14,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
  rowButtons: {
    flexDirection: 'row',
  },
  secondaryButton: {
    flex: 1,
    backgroundColor: palette.graphite,
    borderWidth: 1,
    borderColor: palette.electricBlue,
  },
  secondaryButtonText: {
    color: palette.electricBlue,
    fontSize: 14,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
  spacer: {
    width: 16,
  },
  rejectButton: {
    flex: 1,
    backgroundColor: 'transparent',
    borderWidth: 1,
    borderColor: palette.red + '50',
  },
  rejectButtonText: {
    color: palette.red,
    fontSize: 14,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
  historyContainer: {
    marginBottom: 48,
    alignItems: 'center',
  },
  historyTitle: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    letterSpacing: 2,
    marginBottom: 16,
  },
  historyCard: {
    backgroundColor: palette.deepCharcoal,
    borderRadius: 8,
    padding: 24,
    borderWidth: 1,
    borderColor: palette.graphite,
    alignItems: 'center',
    width: '100%',
  },
  historyStatus: {
    fontSize: 20,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 8,
  },
  historyActor: {
    color: palette.warmWhite,
    fontSize: 14,
    marginBottom: 4,
  },
  historyTime: {
    color: palette.warmNeutralGray,
    fontSize: 12,
  },
});
