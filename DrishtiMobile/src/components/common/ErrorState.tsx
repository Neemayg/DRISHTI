import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { palette } from '../../theme/tokens/colors';

interface ErrorStateProps {
  title?: string;
  message?: string;
}

export const ErrorState: React.FC<ErrorStateProps> = ({ 
  title = "ERROR", 
  message = "We couldn't load the latest incidents." 
}) => {
  return (
    <View style={styles.container}>
      <View style={styles.circle}>
        <Text style={styles.icon}>!</Text>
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
    borderColor: palette.amber + '40',
    justifyContent: 'center',
    alignItems: 'center',
    marginBottom: 24,
  },
  icon: {
    color: palette.amber,
    fontSize: 24,
    fontWeight: 'bold',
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
