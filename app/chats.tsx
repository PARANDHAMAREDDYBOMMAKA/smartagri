import { useRouter } from 'expo-router';
import { useState } from 'react';
import { Pressable, StyleSheet, View } from 'react-native';

import { Button, ErrorNote, Icon, Loading, Page, Text } from '../components/ui';
import { usePastChats } from '../lib/chat';
import { color } from '../lib/theme';

const when = (time: string) =>
  new Date(time).toLocaleString('en-IN', {
    day: 'numeric',
    month: 'short',
    hour: 'numeric',
    minute: '2-digit',
  });

export default function Chats() {
  const router = useRouter();
  const { chats, open, remove } = usePastChats();
  const [deleting, setDeleting] = useState<string | null>(null);
  const back = () => (router.canGoBack() ? router.back() : router.replace('/assistant'));
  return (
    <Page onBack={back}>
      <Text variant="title">Past chats</Text>
      <ErrorNote error={chats.error ?? open.error ?? remove.error} />
      {chats.isPending && <Loading label="Loading your chats" />}
      {chats.data?.length === 0 && <Text>Your chats will be kept here.</Text>}
      {!!chats.data?.length && (
        <View style={styles.list}>
          {chats.data.map((chat, i) => (
            <View key={chat.id} style={i > 0 && styles.divided}>
              <View style={styles.row}>
                <Pressable
                  role="button"
                  onPress={() => open.mutate(chat.id, { onSuccess: back })}
                  style={({ pressed }) => [styles.chat, pressed && styles.pressed]}
                >
                  <Text variant="strong" numberOfLines={2}>
                    {chat.title}
                  </Text>
                  <Text variant="small">
                    {when(chat.updatedAt)}
                    {chat.open ? ', open now' : ''}
                  </Text>
                </Pressable>
                <Pressable
                  role="button"
                  aria-label={`Delete chat: ${chat.title}`}
                  onPress={() => setDeleting(deleting === chat.id ? null : chat.id)}
                  style={styles.delete}
                >
                  <Icon name="trash-can-outline" size={22} tint={color.muted} />
                </Pressable>
              </View>
              {deleting === chat.id && (
                <View style={styles.confirm}>
                  <Button
                    label="Delete this chat for good"
                    kind="danger"
                    onPress={() => remove.mutate(chat.id, { onSuccess: () => setDeleting(null) })}
                    busy={remove.isPending}
                  />
                </View>
              )}
            </View>
          ))}
        </View>
      )}
    </Page>
  );
}

const styles = StyleSheet.create({
  list: { borderRadius: 14, overflow: 'hidden', backgroundColor: color.surface },
  divided: { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: color.line },
  row: { flexDirection: 'row', alignItems: 'center' },
  chat: { flex: 1, paddingVertical: 12, paddingLeft: 16 },
  pressed: { backgroundColor: color.leafWash },
  delete: { width: 52, height: 52, alignItems: 'center', justifyContent: 'center' },
  confirm: { paddingHorizontal: 16, paddingBottom: 14 },
});
