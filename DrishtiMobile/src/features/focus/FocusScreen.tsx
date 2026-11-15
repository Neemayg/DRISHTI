import React, { useEffect } from 'react';
import { View, StyleSheet, SafeAreaView, ScrollView, Text } from 'react-native';
import { palette } from '../../theme/tokens/colors';
import { SystemStatus } from '../../components/drishti/SystemStatus';
import { ThreatCard } from '../../components/drishti/ThreatCard';
import { useThreatStore } from '../../state/stores/threatStore';
import { LoadingState } from '../../components/common/LoadingState';
import { EmptyState } from '../../components/common/EmptyState';
import { ErrorState } from '../../components/common/ErrorState';

export const FocusScreen = ({ navigation }: any) => {
  const { incidents, connectionState, isLoading, startStream, stopStream } = useThreatStore();

  useEffect(() => {
    startStream();
    return () => stopStream();
  }, [startStream, stopStream]);

  const handleInvestigate = (incidentId: string) => {
    navigation.navigate('Investigation', { incidentId });
  };

  if (isLoading && incidents.length === 0) {
    return <LoadingState />;
  }

  if (connectionState === 'ERROR' && incidents.length === 0) {
    return <ErrorState />;
  }

  return (
    <SafeAreaView style={styles.safeArea}>
      <ScrollView contentContainerStyle={styles.container}>
        <View style={styles.headerContainer}>
          <View style={styles.headerRow}>
            <Text style={styles.title}>DRISHTI FOCUS</Text>
            <View style={styles.notificationDot} />
          </View>
          <SystemStatus status={connectionState} />
        </View>

        <View style={styles.section}>
          <Text style={styles.sectionTitle}>REQUIRES ATTENTION</Text>
          {incidents.length === 0 ? (
            <EmptyState />
          ) : (
            incidents.map((incident) => (
              <ThreatCard 
                key={incident.id} 
                record={incident} 
                onPress={() => handleInvestigate(incident.id)} 
              />
            ))
          )}
        </View>
      </ScrollView>
    </SafeAreaView>
  );
};

const styles = StyleSheet.create({
  safeArea: {
    flex: 1,
    backgroundColor: palette.obsidian,
  },
  container: {
    flexGrow: 1,
    padding: 16,
  },
  headerContainer: {
    marginBottom: 32,
    marginTop: 16,
  },
  headerRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: 16,
  },
  notificationDot: {
    width: 12,
    height: 12,
    borderRadius: 6,
    backgroundColor: palette.red,
    borderWidth: 2,
    borderColor: palette.obsidian,
  },
  title: {
    color: palette.warmWhite,
    fontSize: 28,
    fontWeight: 'bold',
    letterSpacing: 3,
  },
  section: {
    marginBottom: 24,
  },
  sectionTitle: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 16,
  },
});
