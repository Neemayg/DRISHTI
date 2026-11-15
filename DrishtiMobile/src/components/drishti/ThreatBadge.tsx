import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { palette } from '../../theme/tokens/colors';
import { RiskLevel } from '../../types/domain';

interface ThreatBadgeProps {
  level: RiskLevel;
}

export const ThreatBadge: React.FC<ThreatBadgeProps> = ({ level }) => {
  const getBadgeStyle = () => {
    switch (level) {
      case 'Critical': return { backgroundColor: palette.red + '20', color: palette.red, borderColor: palette.red };
      case 'High': return { backgroundColor: palette.amber + '20', color: palette.amber, borderColor: palette.amber };
      case 'Medium': return { backgroundColor: palette.electricBlue + '20', color: palette.electricBlue, borderColor: palette.electricBlue };
      case 'Low': return { backgroundColor: palette.graphite, color: palette.warmNeutralGray, borderColor: palette.graphite };
    }
  };

  const config = getBadgeStyle();

  return (
    <View style={[styles.container, { backgroundColor: config.backgroundColor, borderColor: config.borderColor }]}>
      <Text style={[styles.text, { color: config.color }]}>{level.toUpperCase()}</Text>
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    paddingVertical: 4,
    paddingHorizontal: 8,
    borderRadius: 4,
    borderWidth: 1,
    alignSelf: 'flex-start',
  },
  text: {
    fontSize: 10,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
});
