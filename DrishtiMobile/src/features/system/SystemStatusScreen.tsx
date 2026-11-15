import React, { useState } from 'react';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';
import { useThreatStore } from '../../state/stores/threatStore';
import { palette } from '../../theme/tokens/colors';

export const SystemStatusScreen = () => {
  const { systemStatus, startDemo, stopDemo } = useThreatStore();
  const [activeScenario, setActiveScenario] = useState<string | null>(null);

  const handleStart = (scenario: string) => {
    setActiveScenario(scenario);
    startDemo(scenario, 3); // 3 events per second
  };

  const handleStop = () => {
    setActiveScenario(null);
    stopDemo();
  };

  return (
    <Animated.View style={styles.container} entering={FadeIn}>
      <Text style={styles.title}>SYSTEM STATUS</Text>
      
      <View style={styles.statusBox}>
        <StatusRow label="Telemetry Generator" status={systemStatus.telemetry_generator || 'OFFLINE'} />
        <StatusRow label="Inference Engine" status={systemStatus.inference_engine || 'OFFLINE'} />
        <StatusRow label="Risk Engine" status={systemStatus.risk_engine || 'OFFLINE'} />
        <StatusRow label="Model Version" status={systemStatus.model_version || 'UNKNOWN'} />
      </View>

      <Text style={styles.title}>DEMO CONTROLS</Text>
      <View style={styles.controlsGrid}>
        {['NORMAL', 'DDOS', 'EXPLOITATION', 'BRUTE_FORCE', 'RECONNAISSANCE'].map((scenario) => (
          <TouchableOpacity 
            key={scenario}
            style={[styles.scenarioButton, activeScenario === scenario && styles.activeButton]}
            onPress={() => handleStart(scenario)}
          >
            <Text style={[styles.buttonText, activeScenario === scenario && styles.activeButtonText]}>
              {scenario}
            </Text>
          </TouchableOpacity>
        ))}
      </View>
      
      <TouchableOpacity style={styles.stopButton} onPress={handleStop}>
        <Text style={styles.stopButtonText}>STOP GENERATOR</Text>
      </TouchableOpacity>
    </Animated.View>
  );
};

const StatusRow = ({ label, status }: { label: string, status: string }) => (
  <View style={styles.statusRow}>
    <Text style={styles.statusLabel}>{label}</Text>
    <Text style={[styles.statusValue, status === 'OFFLINE' ? {color: palette.red} : {color: palette.emerald}]}>
      {status}
    </Text>
  </View>
);

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: palette.obsidian,
    padding: 16,
  },
  title: {
    color: palette.electricBlue,
    fontSize: 14,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 16,
    marginTop: 24,
  },
  statusBox: {
    backgroundColor: palette.deepCharcoal,
    borderRadius: 8,
    padding: 16,
    borderWidth: 1,
    borderColor: palette.graphite,
  },
  statusRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    marginBottom: 12,
  },
  statusLabel: {
    color: palette.warmNeutralGray,
    fontSize: 14,
  },
  statusValue: {
    fontSize: 14,
    fontWeight: 'bold',
  },
  controlsGrid: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 8,
  },
  scenarioButton: {
    backgroundColor: palette.deepCharcoal,
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: 6,
    borderWidth: 1,
    borderColor: palette.graphite,
    marginBottom: 8,
  },
  activeButton: {
    borderColor: palette.amber,
    backgroundColor: 'rgba(251, 191, 36, 0.1)',
  },
  buttonText: {
    color: palette.warmWhite,
    fontSize: 12,
    fontWeight: 'bold',
  },
  activeButtonText: {
    color: palette.amber,
  },
  stopButton: {
    backgroundColor: palette.red + '20',
    padding: 16,
    borderRadius: 8,
    alignItems: 'center',
    marginTop: 16,
    borderWidth: 1,
    borderColor: palette.red,
  },
  stopButtonText: {
    color: palette.red,
    fontWeight: 'bold',
    letterSpacing: 1,
  }
});
