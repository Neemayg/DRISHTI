import React from 'react';
import { createNativeStackNavigator } from '@react-navigation/native-stack';
import { FocusScreen } from '../../features/focus/FocusScreen';
import { InvestigationScreen } from '../../features/investigation/InvestigationScreen';

const Stack = createNativeStackNavigator();

export const FocusStack = () => {
  return (
    <Stack.Navigator screenOptions={{ headerShown: false }}>
      <Stack.Screen name="FocusHome" component={FocusScreen} />
      <Stack.Screen name="Investigation" component={InvestigationScreen} />
    </Stack.Navigator>
  );
};
