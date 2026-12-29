import { useRouter } from 'expo-router';
import { useState } from 'react';

import { AuthHero } from '../components/auth-hero';
import { Button, ErrorNote, Field, Page } from '../components/ui';
import { useSignIn } from '../lib/session';

export default function SignIn() {
  const router = useRouter();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const signIn = useSignIn<{ email: string; password: string }>('/auth/sign-in');
  const submit = () => signIn.mutate({ email, password });

  return (
    <Page hero={<AuthHero title="Smart Agri" subtitle="Plan your farm work around the weather" />}>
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
      <Field
        label="Password"
        icon="lock-outline"
        secret
        value={password}
        onChangeText={setPassword}
        autoCapitalize="none"
        autoComplete="current-password"
        onSubmitEditing={submit}
      />
      <ErrorNote error={signIn.error} />
      <Button label="Sign in" onPress={submit} busy={signIn.isPending} />
      <Button label="Create an account" kind="secondary" onPress={() => router.push('/sign-up')} />
      <Button label="Forgot password" kind="link" onPress={() => router.push('/forgot-password')} />
    </Page>
  );
}
