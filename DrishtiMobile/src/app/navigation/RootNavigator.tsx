import React from 'react';
import { createBottomTabNavigator } from '@react-navigation/bottom-tabs';
import { FocusStack } from './FocusStack';
import { IncidentsScreen } from '../../features/incidents/IncidentsScreen';
import { TelemetryStreamScreen } from '../../features/telemetry/TelemetryStreamScreen';
import { SystemStatusScreen } from '../../features/system/SystemStatusScreen';
import { SettingsScreen } from '../../features/settings/SettingsScreen';
import { palette } from '../../theme/tokens/colors';

const Tab = createBottomTabNavigator();

export const RootNavigator = () => {
  return (
    <Tab.Navigator
      screenOptions={{
        headerShown: false,
        tabBarStyle: {
          backgroundColor: palette.obsidian,
          borderTopColor: palette.graphite,
        },
        tabBarActiveTintColor: palette.controlledCyan,
        tabBarInactiveTintColor: palette.warmNeutralGray,
      }}
    >
      <Tab.Screen name="Focus" component={FocusStack} />
      <Tab.Screen name="Telemetry" component={TelemetryStreamScreen} />
      <Tab.Screen name="System" component={SystemStatusScreen} />
      <Tab.Screen name="Incidents" component={IncidentsScreen} />
      <Tab.Screen name="Settings" component={SettingsScreen} />
    </Tab.Navigator>
  );
};
