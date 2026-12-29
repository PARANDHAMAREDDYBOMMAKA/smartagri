import { useMutation, useQueryClient } from '@tanstack/react-query';
import * as Linking from 'expo-linking';
import { useRouter } from 'expo-router';
import { useState } from 'react';
import { StyleSheet, View } from 'react-native';

import { Button, ErrorNote, Field, Page, Text } from '../components/ui';
import { api } from '../lib/api';
import { color, space } from '../lib/theme';

const GUIDE = 'https://www.callmebot.com/blog/free-api-whatsapp-messages/';

const steps = [
  "Open CallMeBot's guide and save its phone number to your contacts.",
  'Send that contact the WhatsApp message shown in the guide.',
  'It replies with your key. Enter it below with your number.',
];

export default function WhatsApp() {
  const router = useRouter();
  const client = useQueryClient();
  const [phone, setPhone] = useState('');
  const [key, setKey] = useState('');
  const back = () => (router.canGoBack() ? router.back() : router.replace('/settings'));
  const connect = useMutation({
    mutationFn: async () => {
      await api.put('/channels/whatsapp', { phone, key });
      await client.invalidateQueries({ queryKey: ['me'] });
    },
    onSuccess: back,
  });

  return (
    <Page onBack={back}>
      <Text variant="title">Get alerts on WhatsApp</Text>
      <Text>
        Alerts are sent by CallMeBot, a free service for personal use. It can see your number and
        the text of each alert.
      </Text>
      <View style={styles.steps}>
        {steps.map((step, i) => (
          <View key={step} style={styles.step}>
            <Text variant="heading" style={styles.number}>
              {i + 1}
            </Text>
            <Text style={styles.stepText}>{step}</Text>
          </View>
        ))}
      </View>
      <Button
        label="Open the guide"
        icon="open-in-new"
        kind="secondary"
        onPress={() => Linking.openURL(GUIDE)}
      />
      <Field
        label="WhatsApp number"
        placeholder="98765 43210"
        value={phone}
        onChangeText={setPhone}
        inputMode="tel"
        autoComplete="tel"
      />
      <Field
        label="Key from CallMeBot"
        value={key}
        onChangeText={setKey}
        autoCapitalize="none"
        autoCorrect={false}
        onSubmitEditing={() => connect.mutate()}
      />
      <ErrorNote error={connect.error} />
      <Button
        label="Connect WhatsApp"
        icon="whatsapp"
        onPress={() => connect.mutate()}
        busy={connect.isPending}
      />
      <Text variant="small">You will get a test message to show that it works.</Text>
    </Page>
  );
}

const styles = StyleSheet.create({
  steps: { gap: space.m },
  step: { flexDirection: 'row', gap: space.m },
  number: { width: 20, color: color.leaf },
  stepText: { flex: 1 },
});
