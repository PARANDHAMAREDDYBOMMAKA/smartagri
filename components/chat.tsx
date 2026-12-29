import { memo } from 'react';
import { ActivityIndicator, Pressable, StyleSheet, TextInput, View } from 'react-native';
import Animated, { FadeIn, FadeInDown } from 'react-native-reanimated';

import { color, font, space } from '../lib/theme';
import type { ChatTurn } from '../lib/types';
import { Icon, Text } from './ui';

const LONGEST_QUESTION = 500;

export const Bubble = memo(function Bubble({ turn }: { turn: ChatTurn }) {
  const mine = turn.role === 'user';
  return (
    <Animated.View
      entering={FadeInDown.duration(200)}
      style={[styles.bubble, mine ? styles.mine : styles.theirs]}
    >
      <Text selectable style={mine && styles.mineText}>
        {turn.content}
      </Text>
    </Animated.View>
  );
});

export function Thinking() {
  return (
    <Animated.View entering={FadeIn.delay(150)} style={[styles.bubble, styles.theirs, styles.row]}>
      <ActivityIndicator size="small" color={color.leaf} />
      <Text variant="small">Checking your farm's data</Text>
    </Animated.View>
  );
}

export function Suggestions({
  questions,
  onPick,
}: {
  questions: string[];
  onPick: (question: string) => void;
}) {
  return (
    <View style={styles.suggestions}>
      {questions.map((question) => (
        <Pressable
          key={question}
          role="button"
          onPress={() => onPick(question)}
          style={({ pressed }) => [styles.suggestion, pressed && styles.pressed]}
        >
          <Text style={styles.flex}>{question}</Text>
          <Icon name="arrow-top-right" size={20} tint={color.muted} />
        </Pressable>
      ))}
    </View>
  );
}

export function Composer({
  value,
  onChange,
  onSend,
  busy,
}: {
  value: string;
  onChange: (text: string) => void;
  onSend: () => void;
  busy: boolean;
}) {
  const ready = value.trim() !== '' && !busy;
  return (
    <View style={styles.composer}>
      <TextInput
        aria-label="Your question"
        placeholder="Ask about weather or crops"
        placeholderTextColor={color.muted}
        value={value}
        onChangeText={onChange}
        onSubmitEditing={() => ready && onSend()}
        submitBehavior="submit"
        returnKeyType="send"
        maxLength={LONGEST_QUESTION}
        multiline
        style={styles.input}
      />
      <Pressable
        role="button"
        aria-label="Send question"
        aria-disabled={!ready}
        disabled={!ready}
        onPress={onSend}
        style={[styles.send, !ready && styles.sendIdle]}
      >
        <Icon name="arrow-up" tint={ready ? color.surface : color.muted} />
      </Pressable>
    </View>
  );
}

const styles = StyleSheet.create({
  flex: { flex: 1 },
  row: { flexDirection: 'row', alignItems: 'center', gap: space.s },
  bubble: {
    maxWidth: '86%',
    marginVertical: 5,
    paddingHorizontal: 14,
    paddingVertical: 10,
    borderRadius: 18,
  },
  mine: { alignSelf: 'flex-end', backgroundColor: color.leaf, borderBottomRightRadius: 5 },
  mineText: { color: color.surface },
  theirs: { alignSelf: 'flex-start', backgroundColor: color.surface, borderBottomLeftRadius: 5 },
  suggestions: { borderRadius: 14, overflow: 'hidden', gap: 1, backgroundColor: color.line },
  suggestion: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: space.s,
    minHeight: 54,
    paddingHorizontal: space.m,
    paddingVertical: 10,
    backgroundColor: color.surface,
  },
  pressed: { backgroundColor: color.leafWash },
  composer: {
    flexDirection: 'row',
    alignItems: 'flex-end',
    gap: space.s,
    padding: 5,
    borderRadius: 27,
    borderWidth: 1,
    borderColor: color.line,
    backgroundColor: color.surface,
  },
  input: {
    flex: 1,
    minWidth: 0,
    minHeight: 44,
    maxHeight: 120,
    paddingHorizontal: 14,
    paddingTop: 10,
    paddingBottom: 8,
    fontFamily: font.regular,
    fontSize: 17,
    color: color.ink,
    outlineWidth: 0,
  },
  send: {
    width: 44,
    height: 44,
    borderRadius: 22,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: color.leaf,
  },
  sendIdle: { backgroundColor: color.leafWash },
});
