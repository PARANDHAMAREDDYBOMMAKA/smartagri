import { useMutation } from '@tanstack/react-query';
import { useRouter } from 'expo-router';
import { useState } from 'react';

import { AuthHero } from '../components/auth-hero';
import { Button, ErrorNote, Field, Page } from '../components/ui';
import { api } from '../lib/api';

export default function ForgotPassword() {
  const router = useRouter();
  const [email, setEmail] = useState('');
  const forgot = useMutation({
    mutationFn: () => api.post<{ id: string }>('/auth/forgot', { email }),
    onSuccess: ({ id }) =>
      router.push({ pathname: '/code', params: { id, email: email.trim(), purpose: 'reset' } }),
  });
  const submit = () => forgot.mutate();
  const back = () => (router.canGoBack() ? router.back() : router.replace('/sign-in'));

  return (
    <Page
      hero={
        <AuthHero title="Forgot password" subtitle="We will email you a code" onBack={back} />
      }
    >
      <Field
        label="Your account's email"
        icon="email-outline"
        value={email}
        onChangeText={setEmail}
        inputMode="email"
        autoCapitalize="none"
        autoComplete="email"
        autoCorrect={false}
        onSubmitEditing={submit}
      />
      <ErrorNote error={forgot.error} />
      <Button label="Send code" onPress={submit} busy={forgot.isPending} />
    </Page>
  );
}
