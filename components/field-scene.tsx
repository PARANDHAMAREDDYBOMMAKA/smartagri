import { useRouter } from 'expo-router';
import { memo } from 'react';
import { Pressable, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { font, space } from '../lib/theme';
import type { Weather } from '../lib/types';
import { describe, isRaining, skyFor } from '../lib/weather';
import { Landscape } from './landscape';
import { column, Icon, Text } from './ui';

function greeting(time: string) {
  const hour = Number(time.slice(11, 13));
  if (hour < 12) return 'Good morning';
  return hour < 17 ? 'Good afternoon' : 'Good evening';
}

export const FieldScene = memo(function FieldScene({
  name,
  place,
  now,
}: {
  name: string;
  place: string;
  now: Weather['now'];
}) {
  const router = useRouter();
  const insets = useSafeAreaInsets();
  const [village, mandal, district] = place.split(', ');
  return (
    <Landscape sky={skyFor(now.code, now.isDay)} raining={isRaining(now.code)}>
      <View style={[column, styles.content, { paddingTop: insets.top + space.m }]}>
        <View style={styles.row}>
          <Pressable
            role="button"
            aria-label={`Farm: ${place}. Change it`}
            onPress={() => router.push('/farm')}
            style={[styles.row, styles.flex]}
          >
            <Icon name="map-marker" size={22} tint="#FFFFFF" />
            <View style={styles.flex}>
              <Text variant="strong" style={styles.light}>
                {village}
              </Text>
              <Text variant="small" style={styles.light}>
                {[mandal, district].filter(Boolean).join(', ')}
              </Text>
            </View>
          </Pressable>
          <Pressable
            role="button"
            aria-label="Settings"
            onPress={() => router.push('/settings')}
            style={styles.settings}
          >
            <Icon name="cog-outline" tint="#FFFFFF" />
          </Pressable>
        </View>
        <Text variant="title" style={styles.light}>
          {greeting(now.time)}, {name}
        </Text>
        <View style={styles.row}>
          <Text style={styles.temperature}>{Math.round(now.temperature)}°</Text>
          <Text style={[styles.light, styles.flex]}>
            {describe(now.code, now.isDay).label}, feels like {Math.round(now.feelsLike)}°
          </Text>
        </View>
      </View>
    </Landscape>
  );
});

const styles = StyleSheet.create({
  flex: { flex: 1 },
  content: { paddingHorizontal: space.l, gap: space.s },
  row: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  settings: { width: 44, height: 44, alignItems: 'center', justifyContent: 'center' },
  temperature: { fontFamily: font.light, fontSize: 48, lineHeight: 58, color: '#FFFFFF' },
  light: { color: '#FFFFFF' },
});
