import { memo, useState } from 'react';
import { Pressable, StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';

import { color, space } from '../lib/theme';
import type { Weather } from '../lib/types';
import { dayName, describe } from '../lib/weather';
import { type Task, tasksFor } from '../lib/work';
import { Icon, Text } from './ui';

type Day = Weather['days'][number];

function DayTab({
  day,
  index,
  picked,
  onPick,
}: {
  day: Day;
  index: number;
  picked: boolean;
  onPick: () => void;
}) {
  const { icon, label } = describe(day.code);
  const tint = picked ? color.surface : color.ink;
  return (
    <Pressable
      role="tab"
      aria-selected={picked}
      aria-label={`${dayName(day.date, index)}: ${label}, ${Math.round(day.low)} to ${Math.round(day.high)} degrees`}
      onPress={onPick}
      style={[styles.tab, picked && styles.tabPicked]}
    >
      <Text variant="small" style={{ color: tint }}>
        {dayName(day.date, index, 'short')}
      </Text>
      <Icon name={icon} tint={picked ? color.surface : color.leaf} />
      <Text variant="strong" style={{ color: tint }}>
        {Math.round(day.high)}°
      </Text>
      <Text variant="small" style={picked && { color: color.surface }}>
        {Math.round(day.low)}°
      </Text>
    </Pressable>
  );
}

function TaskRow({ task }: { task: Task }) {
  return (
    <View style={styles.task}>
      <View style={[styles.badge, !task.good && styles.badgeWait]}>
        <Icon name={task.icon} size={22} tint={task.good ? color.leaf : '#7A5310'} />
      </View>
      <View style={styles.flex}>
        <Text variant="small">{task.name}</Text>
        <Text variant="strong">{task.advice}</Text>
      </View>
    </View>
  );
}

function rainText({ rain, rainChance }: Day) {
  const chance = Math.round(rainChance);
  if (rain >= 0.5) return `${Math.round(rain * 10) / 10} mm rain, ${chance}% chance`;
  return chance >= 30 ? `A few drops at most, ${chance}% chance` : 'No rain expected';
}

export const FarmPlan = memo(function FarmPlan({ days }: { days: Day[] }) {
  const [picked, setPicked] = useState(0);
  const index = Math.min(picked, days.length - 1);
  const day = days[index];
  if (!day) return null;
  return (
    <View style={styles.section}>
      <Text variant="heading">Your 5-day farm plan</Text>
      <View style={styles.tabs} role="tablist">
        {days.map((d, i) => (
          <DayTab key={d.date} day={d} index={i} picked={i === index} onPick={() => setPicked(i)} />
        ))}
      </View>
      <Animated.View key={day.date} entering={FadeIn.duration(220)} style={styles.card}>
        <View>
          <Text variant="strong">
            {dayName(day.date, index)}: {describe(day.code).label.toLowerCase()}
          </Text>
          <Text variant="small">
            {rainText(day)}. Gusts up to {Math.round(day.gusts)} km/h.
          </Text>
        </View>
        {tasksFor(day.work).map((task) => (
          <TaskRow key={task.name} task={task} />
        ))}
      </Animated.View>
      <Text variant="small">
        Based on rain, wind and heat only. Check your field, and follow the label when spraying.
      </Text>
    </View>
  );
});

const styles = StyleSheet.create({
  flex: { flex: 1 },
  section: { paddingHorizontal: space.l, paddingTop: space.l, gap: 12 },
  tabs: { flexDirection: 'row', gap: 6 },
  tab: {
    flex: 1,
    alignItems: 'center',
    gap: 2,
    paddingVertical: 10,
    borderRadius: 14,
    backgroundColor: color.surface,
  },
  tabPicked: { backgroundColor: color.leaf },
  card: { gap: space.m, padding: space.m, borderRadius: 14, backgroundColor: color.surface },
  task: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  badge: {
    width: 42,
    height: 42,
    borderRadius: 21,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: color.leafWash,
  },
  badgeWait: { backgroundColor: '#F6ECD6' },
});
