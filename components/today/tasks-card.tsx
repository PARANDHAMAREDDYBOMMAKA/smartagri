import { StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';

import { useTasks } from '../../lib/guide';
import { color } from '../../lib/theme';
import type { FarmAlert } from '../../lib/types';
import { shortDate } from '../../lib/weather';
import { Card, Icon, Loading, Text } from '../ui';

function Warning({ alert }: { alert: FarmAlert }) {
  return (
    <View style={styles.warning}>
      <Icon name="alert" tint={color.danger} />
      <View style={styles.flex}>
        <Text variant="strong" style={{ color: color.danger }}>
          {alert.title}
        </Text>
        <Text>{alert.body}</Text>
        <Text variant="small">{shortDate(alert.date)}</Text>
      </View>
    </View>
  );
}

export function Warnings({ alerts }: { alerts: FarmAlert[] }) {
  return alerts.map((alert) => <Warning key={alert.id} alert={alert} />);
}

export function TasksCard() {
  const tasks = useTasks();
  if (tasks.isError || tasks.data?.length === 0) return null;
  return (
    <Card title="Do this today">
      {!tasks.data && <Loading label="Checking your crop and the weather" />}
      {tasks.data?.map((task, i) => (
        <Animated.View key={task.title} entering={FadeIn.duration(200)} style={styles.task}>
          <View style={[styles.number, task.wait && styles.wait]}>
            {task.wait ? (
              <Icon name="pause" size={18} tint="#7A5310" />
            ) : (
              <Text variant="strong" style={styles.digit}>
                {i + 1}
              </Text>
            )}
          </View>
          <View style={styles.flex}>
            <Text variant="strong">{task.title}</Text>
            <Text>{task.detail}</Text>
          </View>
        </Animated.View>
      ))}
    </Card>
  );
}

const styles = StyleSheet.create({
  flex: { flex: 1 },
  warning: {
    flexDirection: 'row',
    gap: 12,
    padding: 16,
    borderRadius: 16,
    backgroundColor: color.dangerWash,
  },
  task: { flexDirection: 'row', gap: 12 },
  number: {
    width: 30,
    height: 30,
    borderRadius: 15,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: color.leaf,
  },
  wait: { backgroundColor: '#F6ECD6' },
  digit: { color: color.surface, lineHeight: 24 },
});
