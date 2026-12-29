import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useRouter } from 'expo-router';

import { api } from '../lib/api';
import type { Me } from '../lib/types';
import { ErrorNote, Group, Row, ToggleRow } from './ui';

export function NotificationSettings({ me }: { me: Me }) {
  const router = useRouter();
  const client = useQueryClient();
  const { email, dailySummary, whatsappPhone } = me.channels;
  const save = useMutation({
    mutationFn: (next: { email: boolean; dailySummary: boolean }) => api.put('/channels', next),
    onMutate: (next) => {
      client.setQueryData<Me>(['me'], { ...me, channels: { ...me.channels, ...next } });
    },
    onError: () => client.setQueryData(['me'], me),
  });
  const disconnect = useMutation({
    mutationFn: async () => {
      await api.delete('/channels/whatsapp');
      await client.invalidateQueries({ queryKey: ['me'] });
    },
  });
  return (
    <>
      <Group title="Alerts">
        <ToggleRow
          label="Email"
          detail={me.email}
          value={email}
          onChange={(value) => save.mutate({ email: value, dailySummary })}
        />
        <ToggleRow
          label="Morning summary"
          detail="The day's weather and farm plan"
          value={dailySummary}
          onChange={(value) => save.mutate({ email, dailySummary: value })}
        />
        {whatsappPhone ? (
          <Row
            label="Disconnect WhatsApp"
            detail={`Alerts go to ${whatsappPhone}`}
            onPress={() => disconnect.mutate()}
            busy={disconnect.isPending}
          />
        ) : (
          <Row label="Connect WhatsApp" onPress={() => router.push('/whatsapp')} opens />
        )}
      </Group>
      <ErrorNote error={save.error ?? disconnect.error} />
    </>
  );
}
