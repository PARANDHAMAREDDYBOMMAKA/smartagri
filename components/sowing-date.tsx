import { Pressable, StyleSheet, View } from 'react-native';

import { addDays, daysBetween, fullDate, today } from '../lib/dates';
import { color } from '../lib/theme';
import { Icon, Text } from './ui';

function away(date: string) {
  const days = daysBetween(today(), date);
  if (days === 0) return 'Today';
  if (days < 0) return `${-days} ${days === -1 ? 'day' : 'days'} ago`;
  return `In ${days} ${days === 1 ? 'day' : 'days'}`;
}

export function SowingDate({ value, onChange }: { value: string; onChange: (date: string) => void }) {
  const move = (days: number, name: string, icon: 'chevron-left' | 'chevron-right' | 'chevron-double-left' | 'chevron-double-right') => (
    <Pressable
      role="button"
      aria-label={name}
      onPress={() => onChange(addDays(value, days))}
      style={({ pressed }) => [styles.step, pressed && styles.pressed]}
    >
      <Icon name={icon} tint={color.leaf} />
    </Pressable>
  );
  return (
    <View style={styles.row}>
      {move(-7, 'One week earlier', 'chevron-double-left')}
      {move(-1, 'One day earlier', 'chevron-left')}
      <View style={styles.date} aria-live="polite">
        <Text variant="strong">{fullDate(value)}</Text>
        <Text variant="small">{away(value)}</Text>
      </View>
      {move(1, 'One day later', 'chevron-right')}
      {move(7, 'One week later', 'chevron-double-right')}
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: 'row', alignItems: 'center', gap: 4 },
  step: {
    width: 42,
    height: 48,
    alignItems: 'center',
    justifyContent: 'center',
    borderRadius: 10,
    backgroundColor: color.leafWash,
  },
  pressed: { opacity: 0.6 },
  date: { flex: 1, alignItems: 'center' },
});
