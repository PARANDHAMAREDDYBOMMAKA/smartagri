import { useMemo, useState } from 'react';
import { ActivityIndicator, FlatList, KeyboardAvoidingView, Platform, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Bubble, Composer, Suggestions, Thinking } from '../../components/chat';
import { Button, column, ErrorNote, Text } from '../../components/ui';
import { useChat } from '../../lib/chat';
import { color, space } from '../../lib/theme';

const questions = [
  'Can I spray my crop tomorrow?',
  'Do I need to water this week?',
  'Which crops suit this season here?',
  'How do I protect my harvest from rain?',
];

export default function Assistant() {
  const insets = useSafeAreaInsets();
  const { chat, ask, startOver } = useChat();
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
      <View style={[column, styles.header, { paddingTop: insets.top + space.m }]}>
        <Text variant="title" style={styles.flex}>
          Ask
        </Text>
        {!empty && (
          <Button
            label="New chat"
            kind="link"
            icon="plus"
            onPress={() => startOver.mutate()}
            busy={startOver.isPending}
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
                Ask about your weather, crops or season, in any language. Answers use the live
                forecast for your farm.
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
      <View style={[column, styles.footer]}>
        <ErrorNote error={ask.error ?? startOver.error ?? chat.error} />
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
  header: { flexDirection: 'row', alignItems: 'center', paddingLeft: space.l, minHeight: 60 },
  start: { flex: 1, paddingHorizontal: space.l, paddingTop: space.s, gap: space.l },
  messages: { paddingHorizontal: space.m, paddingVertical: space.s },
  footer: { paddingHorizontal: space.m, paddingTop: space.s, paddingBottom: 6, gap: 6 },
  caution: { textAlign: 'center', fontSize: 13 },
});
