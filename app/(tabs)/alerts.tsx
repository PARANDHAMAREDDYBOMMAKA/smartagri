import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { memo } from 'react';
import { ActivityIndicator, FlatList, RefreshControl, StyleSheet, View } from 'react-native';
import Animated, { FadeIn, LinearTransition } from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Button, column, ErrorNote, Icon, Text } from '../../components/ui';
import { api } from '../../lib/api';
import { color, space } from '../../lib/theme';
import type { FarmAlert } from '../../lib/types';
import { type IconName, shortDate } from '../../lib/weather';

const icons: Record<string, IconName> = {
  daily: 'calendar-today',
  rain: 'weather-rainy',
  heavy_rain: 'weather-pouring',
  very_heavy_rain: 'home-flood',
  thunderstorm: 'weather-lightning',
  wind: 'weather-windy',
  heat: 'thermometer-high',
  cold: 'snowflake',
};

const looks = {
  info: { tint: color.leaf, wash: color.leafWash, label: '' },
  watch: { tint: '#7A5310', wash: '#F6ECD6', label: 'Be careful. ' },
  severe: { tint: color.danger, wash: color.dangerWash, label: 'Act now. ' },
};

const AlertRow = memo(function AlertRow({ alert }: { alert: FarmAlert }) {
  const look = looks[alert.severity];
  return (
    <Animated.View entering={FadeIn.duration(250)} layout={LinearTransition} style={styles.row}>
      <View style={[styles.badge, { backgroundColor: look.wash }]}>
        <Icon name={icons[alert.kind] ?? 'bell-outline'} tint={look.tint} />
      </View>
      <View style={styles.message}>
        <Text variant="strong">{alert.title}</Text>
        <Text>{alert.body}</Text>
        <Text variant="small">
          {look.label !== '' && <Text style={{ color: look.tint }}>{look.label}</Text>}
          {shortDate(alert.date)}
        </Text>
      </View>
    </Animated.View>
  );
});

function AllClear() {
  return (
    <View style={styles.clear}>
      <View style={[styles.badge, { backgroundColor: color.leafWash }]}>
        <Icon name="check" tint={color.leaf} />
      </View>
      <View style={styles.message}>
        <Text variant="strong">All clear for the next 5 days</Text>
        <Text variant="small">
          We will tell you when rain, storms, strong wind, extreme heat or frost is on the way.
        </Text>
      </View>
    </View>
  );
}

export default function Alerts() {
  const insets = useSafeAreaInsets();
  const client = useQueryClient();
  const alerts = useQuery({
    queryKey: ['alerts'],
    queryFn: () => api.get<FarmAlert[]>('/alerts'),
    refetchInterval: 5 * 60_000,
  });
  const check = useMutation({
    mutationFn: async () => {
      await api.post('/alerts/check');
      await client.invalidateQueries({ queryKey: ['alerts'] });
    },
  });

  return (
    <FlatList
      data={alerts.data ?? []}
      keyExtractor={(alert) => alert.id}
      renderItem={({ item }) => <AlertRow alert={item} />}
      contentContainerStyle={[column, styles.list, { paddingTop: insets.top + space.l }]}
      refreshControl={
        <RefreshControl refreshing={check.isPending} onRefresh={() => check.mutate()} />
      }
      ListHeaderComponent={
        <View style={styles.header}>
          <Text variant="title">Alerts</Text>
          <ErrorNote error={check.error ?? alerts.error} />
        </View>
      }
      ListEmptyComponent={
        alerts.isPending ? (
          <ActivityIndicator color={color.leaf} />
        ) : alerts.isError ? undefined : (
          <AllClear />
        )
      }
      ListFooterComponent={
        <Button
          label="Check the forecast now"
          kind="secondary"
          onPress={() => check.mutate()}
          busy={check.isPending}
        />
      }
      ListFooterComponentStyle={styles.footer}
    />
  );
}

const styles = StyleSheet.create({
  list: { paddingHorizontal: space.l, paddingBottom: space.xl },
  header: { gap: space.m, paddingBottom: space.m },
  footer: { paddingTop: space.l },
  row: { flexDirection: 'row', gap: space.m, paddingVertical: space.m },
  clear: {
    flexDirection: 'row',
    gap: space.m,
    padding: space.m,
    borderRadius: 14,
    backgroundColor: color.surface,
  },
  badge: {
    width: 44,
    height: 44,
    borderRadius: 22,
    alignItems: 'center',
    justifyContent: 'center',
  },
  message: { flex: 1, gap: 2 },
});
