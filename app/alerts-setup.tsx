import { useRouter } from 'expo-router';
import { StyleSheet, View } from 'react-native';

import { NotificationSettings } from '../components/notification-settings';
import { Button, Page, Text } from '../components/ui';
import { useMe } from '../lib/session';
import { space } from '../lib/theme';

export default function AlertsSetup() {
  const router = useRouter();
  const me = useMe().data;
  if (!me) return null;
  return (
    <Page>
      <View style={styles.intro}>
        <Text variant="small">Step 2 of 2</Text>
        <Text variant="title">How should we alert you?</Text>
        <Text>You can change this later in Settings.</Text>
      </View>
      <NotificationSettings me={me} />
      <Button label="Go to my farm" onPress={() => router.replace('/')} />
    </Page>
  );
}

const styles = StyleSheet.create({ intro: { gap: space.s, paddingTop: space.m } });
