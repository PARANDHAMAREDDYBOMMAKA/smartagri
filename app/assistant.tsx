import { useRouter } from 'expo-router';
import { useMemo, useState } from 'react';
import { ActivityIndicator, FlatList, KeyboardAvoidingView, Platform, Pressable, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Bubble, Composer, Suggestions, Thinking } from '../components/chat';
import { Button, column, ErrorNote, Icon, Text } from '../components/ui';
import { useChat } from '../lib/chat';
import { color, space } from '../lib/theme';

const questions = [
  'What should I sow in this karthi?',
  'Which crop earns more now, groundnut or tomato?',
  'When should I plough for groundnut?',
  'Will it rain this week?',
];

export default function Assistant() {
  const router = useRouter();
  const insets = useSafeAreaInsets();
  const { chat, ask, startNew } = useChat();
  const [text, setText] = useState('');
  const newestFirst = useMemo(() => [...(chat.data ?? [])].reverse(), [chat.data]);
  const empty = newestFirst.length === 0;

  const send = (question = text) => {
    const trimmed = question.trim();
    if (trimmed === '' || ask.isPending) return;
    setText('');
    ask.mutate(trimmed, { onError: () => setText(trimmed) });
  };

  return (
    <KeyboardAvoidingView
      style={styles.screen}
      behavior={Platform.OS === 'web' ? undefined : 'padding'}
    >
      <View style={[column, styles.header, { paddingTop: insets.top + space.s }]}>
        <Pressable
          role="button"
          aria-label="Go back"
          onPress={() => (router.canGoBack() ? router.back() : router.replace('/'))}
          style={styles.icon}
        >
          <Icon name="arrow-left" />
        </Pressable>
        <Text variant="heading" style={styles.flex}>
          Ask
        </Text>
        <Pressable
          role="button"
          aria-label="Past chats"
          onPress={() => router.push('/chats')}
          style={styles.icon}
        >
          <Icon name="history" />
        </Pressable>
        {!empty && (
          <Button
            label="New chat"
            kind="link"
            icon="plus"
            onPress={() => startNew.mutate()}
            busy={startNew.isPending}
          />
        )}
      </View>
      {empty ? (
        <View style={[column, styles.start]}>
          {chat.isPending ? (
            <ActivityIndicator color={color.leaf} />
          ) : (
            <>
              <Text>
                Ask about crops, karthis, prices or weather. Answers use details of your farm and
                trusted websites.
              </Text>
              <Suggestions questions={questions} onPick={send} />
            </>
          )}
        </View>
      ) : (
        <FlatList
          inverted
          data={newestFirst}
          keyExtractor={(_, i) => String(newestFirst.length - i)}
          renderItem={({ item }) => <Bubble turn={item} />}
          ListHeaderComponent={ask.isPending ? <Thinking /> : undefined}
          keyboardShouldPersistTaps="handled"
          keyboardDismissMode="interactive"
          style={styles.flex}
          contentContainerStyle={[column, styles.messages]}
        />
      )}
      <View style={[column, styles.footer, { paddingBottom: insets.bottom + 6 }]}>
        <ErrorNote error={ask.error ?? startNew.error ?? chat.error} />
        <Composer value={text} onChange={setText} onSend={() => send()} busy={ask.isPending} />
        <Text variant="small" style={styles.caution}>
          It can make mistakes. Follow the label for chemicals.
        </Text>
      </View>
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  flex: { flex: 1 },
  screen: { flex: 1, backgroundColor: color.paper },
  header: { flexDirection: 'row', alignItems: 'center', paddingHorizontal: space.s, minHeight: 56 },
  icon: { width: 46, height: 46, alignItems: 'center', justifyContent: 'center' },
  start: { flex: 1, paddingHorizontal: space.l, paddingTop: space.s, gap: space.l },
  messages: { paddingHorizontal: space.m, paddingVertical: space.s },
  footer: { paddingHorizontal: space.m, paddingTop: space.s, gap: 6 },
  caution: { textAlign: 'center', fontSize: 13 },
});
