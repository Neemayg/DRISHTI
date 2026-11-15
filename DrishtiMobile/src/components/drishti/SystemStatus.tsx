import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { palette } from '../../theme/tokens/colors';

interface SystemStatusProps {
  status: 'LIVE' | 'STALE' | 'DEGRADED' | 'OFFLINE' | 'ERROR';
}

export const SystemStatus: React.FC<SystemStatusProps> = ({ status }) => {
  const getStatusConfig = () => {
    switch (status) {
      case 'LIVE': return { color: palette.emerald, label: 'Live intelligence' };
      case 'STALE': return { color: palette.amber, label: 'Showing last known intelligence' };
      case 'OFFLINE': return { color: palette.warmNeutralGray, label: 'Connection unavailable' };
      case 'ERROR': return { color: palette.red, label: "We couldn't load the latest incidents." };
      case 'DEGRADED': return { color: palette.amber, label: 'Intelligence engine temporarily unavailable.' };
    }
  };

  const config = getStatusConfig();

  return (
    <View style={styles.container}>
      <View style={[styles.indicator, { backgroundColor: config.color }]} />
      <Text style={styles.label}>{config.label}</Text>
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingVertical: 8,
    paddingHorizontal: 12,
    backgroundColor: palette.graphite,
    borderRadius: 8,
    alignSelf: 'flex-start',
  },
  indicator: {
    width: 8,
    height: 8,
    borderRadius: 4,
    marginRight: 8,
  },
  label: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    textTransform: 'uppercase',
    letterSpacing: 0.5,
  },
});
