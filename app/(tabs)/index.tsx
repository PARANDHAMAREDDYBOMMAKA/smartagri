import { useQuery } from '@tanstack/react-query';
import { Redirect, useIsFocused } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import { ActivityIndicator, RefreshControl, ScrollView, StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';

import { FarmPlan } from '../../components/farm-plan';
import { FieldScene } from '../../components/field-scene';
import { Hours } from '../../components/forecast';
import { Button, column, ErrorNote, Text } from '../../components/ui';
import { api } from '../../lib/api';
import { useMe } from '../../lib/session';
import { color, space } from '../../lib/theme';
import type { Weather } from '../../lib/types';

export default function Home() {
  const focused = useIsFocused();
  const me = useMe().data;
  const farm = me?.farm;
  const weather = useQuery({
    queryKey: ['weather', 'farm-plan'],
    queryFn: () => api.get<Weather>('/weather'),
    enabled: !!farm,
    staleTime: 10 * 60_000,
    refetchInterval: 15 * 60_000,
  });
  if (!farm) return <Redirect href="/farm" />;
  if (weather.data) {
    const { now, hours, days } = weather.data;
    return (
      <ScrollView
        contentInsetAdjustmentBehavior="never"
        refreshControl={
          <RefreshControl
            refreshing={weather.isRefetching}
            onRefresh={() => {
              weather.refetch();
            }}
          />
        }
      >
        {focused && <StatusBar style="light" />}
        <Animated.View entering={FadeIn.duration(300)}>
          <FieldScene name={me.name} place={farm.place} weather={weather.data} />
          <View style={column}>
            <FarmPlan days={days} />
            <Hours hours={hours} />
            <Text variant="small" style={styles.air}>
              Humidity {Math.round(now.humidity)}%. Wind {Math.round(now.wind)} km/h, gusts up to{' '}
              {Math.round(now.gusts)} km/h.
            </Text>
            <Text variant="small" style={styles.credit}>
              Weather data by Open-Meteo.com.
            </Text>
          </View>
        </Animated.View>
      </ScrollView>
    );
  }
  if (weather.isError) {
    return (
      <View style={styles.waiting}>
        <ErrorNote error={weather.error} />
        <Button label="Try again" onPress={() => weather.refetch()} busy={weather.isFetching} />
      </View>
    );
  }
  return (
    <View style={styles.waiting}>
      <ActivityIndicator size="large" color={color.leaf} />
      <Text>Getting the weather for {farm.place.split(',')[0]}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  air: { paddingHorizontal: space.l, paddingTop: space.s },
  credit: { paddingHorizontal: space.l, paddingVertical: space.xl },
  waiting: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    gap: space.l,
    padding: space.l,
  },
});
