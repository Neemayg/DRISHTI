import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { palette } from '../../theme/tokens/colors';

interface EmptyStateProps {
  title?: string;
  message?: string;
}

export const EmptyState: React.FC<EmptyStateProps> = ({ 
  title = "SYSTEM HEALTHY", 
  message = "No high-priority threats detected." 
}) => {
  return (
    <View style={styles.container}>
      <View style={styles.circle}>
        <View style={styles.innerCircle} />
      </View>
      <Text style={styles.title}>{title}</Text>
      <Text style={styles.message}>{message}</Text>
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    backgroundColor: palette.obsidian,
    padding: 24,
  },
  circle: {
    width: 64,
    height: 64,
    borderRadius: 32,
    borderWidth: 2,
    borderColor: palette.emerald + '40',
    justifyContent: 'center',
    alignItems: 'center',
    marginBottom: 24,
  },
  innerCircle: {
    width: 32,
    height: 32,
    borderRadius: 16,
    backgroundColor: palette.emerald,
  },
  title: {
    color: palette.warmWhite,
    fontSize: 18,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 12,
  },
  message: {
    color: palette.warmNeutralGray,
    fontSize: 14,
    textAlign: 'center',
  },
});
