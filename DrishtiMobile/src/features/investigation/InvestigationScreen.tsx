import React from 'react';
import { View, StyleSheet, SafeAreaView, ScrollView, TouchableOpacity, Text } from 'react-native';
import { palette } from '../../theme/tokens/colors';
import { IncidentHeader } from '../../components/drishti/IncidentHeader';
import { EvidenceChain } from '../../components/drishti/EvidenceChain';
import { ExplanationPanel } from '../../components/drishti/ExplanationPanel';
import { RecommendationCard } from '../../components/drishti/RecommendationCard';
import { DecisionPanel } from '../../components/drishti/DecisionPanel';
import { DecisionStatus } from '../../types/domain';
import { useThreatStore } from '../../state/stores/threatStore';
import { ThreatApiAdapter } from '../../services/api/adapters';

export const InvestigationScreen = ({ route, navigation }: any) => {
  const { incidentId } = route.params;
  const { incidents, updateDecision } = useThreatStore();
  
  const record = incidents.find(inc => inc.id === incidentId);

  if (!record) {
    return (
      <SafeAreaView style={styles.safeArea}>
        <Text style={{color: 'white', padding: 20}}>Incident not found.</Text>
      </SafeAreaView>
    );
  }

  const handleDecision = async (decision: DecisionStatus) => {
    // Optimistically update UI
    updateDecision(incidentId, decision);
    try {
      // Fire network request
      await ThreatApiAdapter.submitDecision(incidentId, decision);
    } catch (err) {
      console.warn('Failed to sync decision to backend:', err);
    }
  };

  return (
    <SafeAreaView style={styles.safeArea}>
      <View style={styles.topBar}>
        <TouchableOpacity onPress={() => navigation.goBack()} style={styles.backButton}>
          <Text style={styles.backButtonText}>← BACK</Text>
        </TouchableOpacity>
      </View>
      <ScrollView contentContainerStyle={styles.container}>
        <IncidentHeader record={record} />
        <EvidenceChain evidence={record.evidence} />
        <ExplanationPanel explanation={record.explanation} />
        
        {record.raw_log_id && (
          <View style={styles.traceabilityContainer}>
            <Text style={styles.traceabilityTitle}>TRACEABILITY</Text>
            <View style={styles.logIdBadge}>
              <Text style={styles.logIdText}>RAW_LOG_ID: {record.raw_log_id}</Text>
            </View>
          </View>
        )}
        
        <RecommendationCard recommendation={record.recommendation} />
        <DecisionPanel 
          initialStatus={record.decision.status} 
          onDecision={handleDecision} 
        />
      </ScrollView>
    </SafeAreaView>
  );
};

const styles = StyleSheet.create({
  safeArea: {
    flex: 1,
    backgroundColor: palette.obsidian,
  },
  topBar: {
    paddingHorizontal: 16,
    paddingVertical: 12,
    borderBottomWidth: 1,
    borderBottomColor: palette.graphite,
  },
  backButton: {
    alignSelf: 'flex-start',
  },
  backButtonText: {
    color: palette.controlledCyan,
    fontSize: 12,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
  container: {
    flexGrow: 1,
    padding: 16,
  },
  traceabilityContainer: {
    marginVertical: 16,
    padding: 16,
    backgroundColor: palette.deepCharcoal,
    borderRadius: 8,
    borderWidth: 1,
    borderColor: palette.graphite,
  },
  traceabilityTitle: {
    color: palette.electricBlue,
    fontSize: 12,
    fontWeight: 'bold',
    letterSpacing: 2,
    marginBottom: 8,
  },
  logIdBadge: {
    backgroundColor: 'rgba(255,255,255,0.05)',
    padding: 8,
    borderRadius: 4,
  },
  logIdText: {
    color: palette.warmNeutralGray,
    fontFamily: 'Courier',
    fontSize: 12,
  },
});
