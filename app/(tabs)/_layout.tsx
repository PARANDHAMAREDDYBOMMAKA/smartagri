import { Tabs } from 'expo-router';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Icon } from '../../components/ui';
import { color, font } from '../../lib/theme';
import type { IconName } from '../../lib/weather';

const icon =
  (name: IconName, activeName: IconName) =>
  ({ color: tint, focused }: { color: unknown; focused: boolean }) => (
    <Icon name={focused ? activeName : name} tint={String(tint)} />
  );

export default function TabsLayout() {
  const { bottom } = useSafeAreaInsets();
  return (
    <Tabs
      screenOptions={{
        headerShown: false,
        animation: 'fade',
        tabBarHideOnKeyboard: true,
        tabBarActiveTintColor: color.leaf,
        tabBarInactiveTintColor: color.muted,
        tabBarLabelStyle: { fontFamily: font.semibold, fontSize: 12, lineHeight: 21 },
        tabBarStyle: {
          height: 72 + bottom,
          paddingTop: 6,
          paddingBottom: bottom + 6,
          backgroundColor: color.surface,
          borderTopColor: color.line,
        },
        sceneStyle: { backgroundColor: color.paper },
      }}
    >
      <Tabs.Screen
        name="index"
        options={{ title: 'My farm', tabBarIcon: icon('sprout-outline', 'sprout') }}
      />
      <Tabs.Screen
        name="assistant"
        options={{ title: 'Ask', tabBarIcon: icon('message-question-outline', 'message-question') }}
      />
      <Tabs.Screen name="alerts" options={{ title: 'Alerts', tabBarIcon: icon('bell-outline', 'bell') }} />
      <Tabs.Screen name="settings" options={{ title: 'Settings', tabBarIcon: icon('cog-outline', 'cog') }} />
    </Tabs>
  );
}
