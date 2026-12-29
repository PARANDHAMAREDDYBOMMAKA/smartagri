import { useState } from 'react';
import { StyleSheet } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';

import { api } from '../lib/api';
import { useSignOut } from '../lib/session';
import { space } from '../lib/theme';
import type { Me } from '../lib/types';
import { Button, ErrorNote, Field, Group, Row, Text } from './ui';

function DeleteAccount({ onCancel }: { onCancel: () => void }) {
  const [password, setPassword] = useState('');
  const remove = useSignOut((input: { password: string }) => api.delete('/me', input));
  return (
    <Animated.View entering={FadeIn.duration(200)} style={styles.confirm}>
      <Text>
        This permanently deletes your account, farm and alerts. Enter your password to confirm.
      </Text>
      <Field
        label="Password"
        secret
        value={password}
        onChangeText={setPassword}
        autoCapitalize="none"
        autoComplete="current-password"
      />
      <ErrorNote error={remove.error} />
      <Button
        label="Delete my account"
        kind="danger"
        onPress={() => remove.mutate({ password })}
        busy={remove.isPending}
      />
      <Button label="Keep my account" kind="link" onPress={onCancel} />
    </Animated.View>
  );
}

export function AccountSettings({ me }: { me: Me }) {
  const [deleting, setDeleting] = useState(false);
  const signOut = useSignOut(() => api.post('/auth/sign-out'));
  const signOutAll = useSignOut(() => api.post('/auth/sign-out-everywhere'));
  return (
    <>
      <Group title="Account">
        <Row label={me.name} detail={me.email} />
        <Row label="Sign out" onPress={() => signOut.mutate()} busy={signOut.isPending} />
        <Row
          label="Sign out on all devices"
          onPress={() => signOutAll.mutate()}
          busy={signOutAll.isPending}
        />
        {!deleting && <Row label="Delete account" danger onPress={() => setDeleting(true)} />}
      </Group>
      <ErrorNote error={signOut.error ?? signOutAll.error} />
      {deleting && <DeleteAccount onCancel={() => setDeleting(false)} />}
    </>
  );
}

const styles = StyleSheet.create({ confirm: { gap: space.m } });
