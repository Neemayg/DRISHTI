import React from 'react';
import { View, Text, StyleSheet } from 'react-native';

export const IntelligenceScreen = () => {
  return (
    <View style={styles.container}>
      <Text style={styles.text}>INTELLIGENCE</Text>
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    backgroundColor: '#0B0C10',
  },
  text: {
    color: '#F8F9FA',
    fontSize: 24,
    fontWeight: 'bold',
  },
});
