import { useIsFocused } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import { Pressable, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { color, space } from '../lib/theme';
import { Landscape } from './landscape';
import { Icon, Text } from './ui';

export function AuthHero({
  title,
  subtitle,
  onBack,
}: {
  title: string;
  subtitle: string;
  onBack?: () => void;
}) {
  const { top } = useSafeAreaInsets();
  const focused = useIsFocused();
  return (
    <Landscape sky="clear">
      {focused && <StatusBar style="light" />}
      <View style={[styles.content, { paddingTop: top + (onBack ? space.s : space.xl) }]}>
        {onBack && (
          <Pressable onPress={onBack} role="button" aria-label="Go back" style={styles.back}>
            <Icon name="arrow-left" tint={color.surface} />
          </Pressable>
        )}
        <Text variant="title" style={styles.light}>
          {title}
        </Text>
        <Text style={styles.light}>{subtitle}</Text>
      </View>
    </Landscape>
  );
}

const styles = StyleSheet.create({
  content: { width: '100%', maxWidth: 480, alignSelf: 'center', paddingHorizontal: space.l },
  back: { width: 44, height: 44, marginLeft: -10, alignItems: 'center', justifyContent: 'center' },
  light: { color: color.surface },
});
