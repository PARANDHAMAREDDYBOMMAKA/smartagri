import { useRouter } from 'expo-router';
import { ScrollView, StyleSheet } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { AccountSettings } from '../../components/account-settings';
import { NotificationSettings } from '../../components/notification-settings';
import { column, Group, Row, Text } from '../../components/ui';
import { useMe } from '../../lib/session';
import { space } from '../../lib/theme';

export default function Settings() {
  const insets = useSafeAreaInsets();
  const router = useRouter();
  const me = useMe().data;
  if (!me) return null;

  return (
    <ScrollView
      keyboardShouldPersistTaps="handled"
      contentContainerStyle={[column, styles.content, { paddingTop: insets.top + space.l }]}
    >
      <Text variant="title">Settings</Text>
      <Group title="Farm">
        <Row
          label="Location"
          detail={me.farm?.place ?? 'Not set'}
          onPress={() => router.push('/farm')}
          opens
        />
      </Group>
      <NotificationSettings me={me} />
      <AccountSettings me={me} />
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  content: { paddingHorizontal: space.l, paddingBottom: space.xl, gap: 28 },
});
