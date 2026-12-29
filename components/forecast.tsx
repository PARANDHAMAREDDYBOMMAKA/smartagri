import { memo } from 'react';
import { ScrollView, StyleSheet, View } from 'react-native';

import { color, space } from '../lib/theme';
import type { Weather } from '../lib/types';
import { describe, hourName } from '../lib/weather';
import { Icon, Text } from './ui';

const WORTH_SHOWING_PERCENT = 10;

export const Hours = memo(function Hours({ hours }: { hours: Weather['hours'] }) {
  return (
    <View style={styles.section}>
      <Text variant="heading" style={styles.title}>
        Next 24 hours
      </Text>
      <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={styles.hours}>
        {hours.map((hour, i) => {
          const { icon, label } = describe(hour.code, hour.isDay);
          const name = hourName(hour.time, i);
          const temperature = Math.round(hour.temperature);
          const rainChance = Math.round(hour.rainChance);
          return (
            <View
              key={hour.time}
              style={styles.hour}
              accessible
              aria-label={`${name}: ${label}, ${temperature} degrees, ${rainChance} percent chance of rain`}
            >
              <Text variant="small">{name}</Text>
              <Icon name={icon} tint={color.leaf} />
              <Text variant="strong">{temperature}°</Text>
              <Text variant="small" style={styles.rain}>
                {rainChance >= WORTH_SHOWING_PERCENT ? `${rainChance}%` : ' '}
              </Text>
            </View>
          );
        })}
      </ScrollView>
    </View>
  );
});

const styles = StyleSheet.create({
  section: { paddingTop: 28 },
  title: { paddingHorizontal: space.l },
  hours: { paddingHorizontal: space.m, paddingTop: space.s },
  hour: { width: 62, alignItems: 'center', gap: space.xs, paddingVertical: space.s },
  rain: { color: color.water },
});
