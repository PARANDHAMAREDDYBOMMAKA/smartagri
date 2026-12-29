import { memo } from 'react';
import { StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { font, space } from '../lib/theme';
import type { Weather } from '../lib/types';
import { describe, isRaining, skyFor } from '../lib/weather';
import { headlineFor } from '../lib/work';
import { Landscape } from './landscape';
import { column, Text } from './ui';

function greeting(time: string) {
  const hour = Number(time.slice(11, 13));
  if (hour < 12) return 'Good morning';
  return hour < 17 ? 'Good afternoon' : 'Good evening';
}

export const FieldScene = memo(function FieldScene({
  name,
  place,
  weather: { now, days },
}: {
  name: string;
  place: string;
  weather: Weather;
}) {
  const insets = useSafeAreaInsets();
  return (
    <Landscape sky={skyFor(now.code, now.isDay)} raining={isRaining(now.code)}>
      <View style={[column, styles.content, { paddingTop: insets.top + space.l }]}>
        <Text style={styles.light}>
          {greeting(now.time)}, {name}
        </Text>
        <Text variant="title" style={styles.light}>
          {days[0] ? headlineFor(days[0].work) : place.split(', ')[0]}
        </Text>
        <View style={styles.now}>
          <Text style={styles.temperature}>{Math.round(now.temperature)}°</Text>
          <View style={styles.flex}>
            <Text variant="strong" style={styles.light}>
              {place.split(', ')[0]}
            </Text>
            <Text style={styles.light}>
              {describe(now.code, now.isDay).label}, feels like {Math.round(now.feelsLike)}°
            </Text>
          </View>
        </View>
      </View>
    </Landscape>
  );
});

const styles = StyleSheet.create({
  flex: { flex: 1 },
  content: { paddingHorizontal: space.l, gap: space.xs },
  now: { flexDirection: 'row', alignItems: 'center', gap: space.m, paddingTop: space.s },
  temperature: { fontFamily: font.light, fontSize: 60, lineHeight: 72, color: '#FFFFFF' },
  light: { color: '#FFFFFF' },
});
