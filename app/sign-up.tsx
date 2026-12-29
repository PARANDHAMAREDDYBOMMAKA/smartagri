import { useMutation } from '@tanstack/react-query';
import { useRouter } from 'expo-router';
import { useState } from 'react';
import { StyleSheet, View } from 'react-native';

import { AuthHero } from '../components/auth-hero';
import { Button, ErrorNote, Field, Icon, Page, Text } from '../components/ui';
import { api } from '../lib/api';
import { color, space } from '../lib/theme';

const SHORTEST_PASSWORD = 8;

function PasswordCheck({ password }: { password: string }) {
  const missing = SHORTEST_PASSWORD - password.length;
  const good = missing <= 0;
  const message = good
    ? 'Password is long enough'
    : password === ''
      ? `Use at least ${SHORTEST_PASSWORD} characters`
      : `${missing} more ${missing === 1 ? 'character' : 'characters'} needed`;
  return (
    <View style={styles.check} aria-live="polite">
      <Icon
        name={good ? 'check-circle' : 'circle-outline'}
        size={18}
        tint={good ? color.leaf : color.muted}
      />
      <Text variant="small" style={good && { color: color.leaf }}>
        {message}
      </Text>
    </View>
  );
}

export default function SignUp() {
  const router = useRouter();
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const signUp = useMutation({
    mutationFn: () => api.post<{ id: string }>('/auth/sign-up', { name, email, password }),
    onSuccess: ({ id }) =>
      router.push({ pathname: '/code', params: { id, email: email.trim(), purpose: 'sign-up' } }),
  });
  const submit = () => signUp.mutate();
  const goToSignIn = () => (router.canGoBack() ? router.back() : router.replace('/sign-in'));

  return (
    <Page
      hero={
        <AuthHero
          title="Create your account"
          subtitle="Free, and ready in about a minute"
          onBack={goToSignIn}
        />
      }
    >
      <Field
        label="Your name"
        icon="account-outline"
        value={name}
        onChangeText={setName}
        autoComplete="name"
        autoCapitalize="words"
      />
      <Field
        label="Email"
        icon="email-outline"
        value={email}
        onChangeText={setEmail}
        inputMode="email"
        autoCapitalize="none"
        autoComplete="email"
        autoCorrect={false}
      />
      <View style={styles.password}>
        <Field
          label="Password"
          icon="lock-outline"
          secret
          value={password}
          onChangeText={setPassword}
          autoCapitalize="none"
          autoComplete="new-password"
          onSubmitEditing={submit}
        />
        <PasswordCheck password={password} />
      </View>
      <ErrorNote error={signUp.error} />
      <Button label="Create account" onPress={submit} busy={signUp.isPending} />
      <Button label="I already have an account" kind="link" onPress={goToSignIn} />
    </Page>
  );
}

const styles = StyleSheet.create({
  password: { gap: space.s },
  check: { flexDirection: 'row', alignItems: 'center', gap: 6 },
});
