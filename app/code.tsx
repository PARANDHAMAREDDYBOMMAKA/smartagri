import { Redirect, useLocalSearchParams, useRouter } from 'expo-router';
import { useState } from 'react';

import { AuthHero } from '../components/auth-hero';
import { CodeInput } from '../components/code-input';
import { Button, ErrorNote, Field, Page, Text } from '../components/ui';
import { useSignIn } from '../lib/session';

export default function Code() {
  const router = useRouter();
  const { id, email, purpose } = useLocalSearchParams<{
    id?: string;
    email?: string;
    purpose?: 'sign-up' | 'reset';
  }>();
  const resetting = purpose === 'reset';
  const [code, setCode] = useState('');
  const [password, setPassword] = useState('');
  const confirm = useSignIn<{ id?: string; code: string; password?: string }>(
    resetting ? '/auth/reset' : '/auth/verify',
  );
  if (!id) return <Redirect href="/sign-in" />;
  const submit = (entered = code) =>
    confirm.mutate({ id, code: entered, password: resetting ? password : undefined });
  const back = () => (router.canGoBack() ? router.back() : router.replace('/sign-in'));

  return (
    <Page
      hero={
        <AuthHero
          title="Check your email"
          subtitle="Enter the 6-digit code we sent you"
          onBack={back}
        />
      }
    >
      <Text>
        {resetting
          ? `If ${email} has an account, its code is on the way. It works for 10 minutes.`
          : `We sent it to ${email}. It works for 10 minutes.`}
      </Text>
      <CodeInput value={code} onChange={setCode} onComplete={resetting ? undefined : submit} />
      {resetting && (
        <Field
          label="New password"
          icon="lock-outline"
          hint="At least 8 characters. Your other devices will be signed out."
          secret
          value={password}
          onChangeText={setPassword}
          autoCapitalize="none"
          autoComplete="new-password"
          onSubmitEditing={() => submit()}
        />
      )}
      <ErrorNote error={confirm.error} />
      <Button
        label={resetting ? 'Save new password' : 'Confirm email'}
        onPress={() => submit()}
        busy={confirm.isPending}
      />
      <Text variant="small">
        No email? Check your spam folder, or go back and send a new code.
      </Text>
    </Page>
  );
}
