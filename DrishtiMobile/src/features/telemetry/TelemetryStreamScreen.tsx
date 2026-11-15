import React from 'react';
import { View, Text, StyleSheet, FlatList } from 'react-native';
import Animated, { FadeInLeft, Layout } from 'react-native-reanimated';
import { useThreatStore } from '../../state/stores/threatStore';
import { palette } from '../../theme/tokens/colors';

export const TelemetryStreamScreen = () => {
  const { logs } = useThreatStore();

  const renderItem = ({ item, index }: { item: any; index: number }) => {
    return (
      <Animated.View 
        style={styles.logCard}
        entering={FadeInLeft.delay(index * 50)}
        layout={Layout.springify()}
      >
        <View style={styles.logHeader}>
          <Text style={styles.eventId}>{item.event_id}</Text>
          <Text style={styles.timestamp}>{new Date(item.timestamp).toLocaleTimeString()}</Text>
        </View>
        <View style={styles.logBody}>
          <Text style={styles.logText}>SRC: {item.source_ip}:{item.source_port}</Text>
          <Text style={styles.logText}>DST: {item.destination_ip}:{item.destination_port}</Text>
          <Text style={styles.logText}>PROTO: {item.protocol?.toUpperCase()}</Text>
          <View style={styles.metricsRow}>
            <Text style={styles.metricText}>BYTES: {item.src_bytes + item.dst_bytes}</Text>
            <Text style={styles.metricText}>PKTS: {item.src_pkts + item.dst_pkts}</Text>
          </View>
          <View style={styles.statusBadge}>
            <Text style={styles.statusText}>ANALYZED</Text>
          </View>
        </View>
      </Animated.View>
    );
  };

  return (
    <View style={styles.container}>
      <Text style={styles.title}>LIVE TELEMETRY STREAM</Text>
      <FlatList
        data={logs}
        keyExtractor={(item, idx) => item.event_id || idx.toString()}
        renderItem={renderItem}
        contentContainerStyle={styles.list}
      />
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: palette.obsidian,
  },
  title: {
    color: palette.electricBlue,
    fontSize: 14,
    fontWeight: 'bold',
    letterSpacing: 2,
    padding: 16,
    textAlign: 'center',
    borderBottomWidth: 1,
    borderBottomColor: palette.graphite,
  },
  list: {
    padding: 16,
  },
  logCard: {
    backgroundColor: palette.deepCharcoal,
    borderRadius: 8,
    padding: 16,
    marginBottom: 12,
    borderLeftWidth: 3,
    borderLeftColor: palette.emerald,
  },
  logHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    marginBottom: 8,
  },
  eventId: {
    color: palette.warmNeutralGray,
    fontSize: 12,
    fontFamily: 'Courier',
  },
  timestamp: {
    color: palette.warmNeutralGray,
    fontSize: 12,
  },
  logBody: {
    gap: 4,
  },
  logText: {
    color: palette.warmWhite,
    fontSize: 13,
    fontFamily: 'Courier',
  },
  metricsRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    marginTop: 8,
    paddingTop: 8,
    borderTopWidth: 1,
    borderTopColor: palette.graphite,
  },
  metricText: {
    color: palette.amber,
    fontSize: 12,
    fontFamily: 'Courier',
  },
  statusBadge: {
    alignSelf: 'flex-start',
    backgroundColor: 'rgba(52, 211, 153, 0.1)',
    paddingHorizontal: 8,
    paddingVertical: 4,
    borderRadius: 4,
    marginTop: 8,
  },
  statusText: {
    color: palette.emerald,
    fontSize: 10,
    fontWeight: 'bold',
    letterSpacing: 1,
  },
});
