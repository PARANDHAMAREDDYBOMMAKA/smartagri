import { useRouter } from 'expo-router';

import { AccountSettings } from '../components/account-settings';
import { NotificationSettings } from '../components/notification-settings';
import { Group, Page, Row, Text } from '../components/ui';
import { useMe } from '../lib/session';

export default function Settings() {
  const router = useRouter();
  const me = useMe().data;
  if (!me) return null;
  return (
    <Page onBack={() => (router.canGoBack() ? router.back() : router.replace('/'))}>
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
    </Page>
  );
}
