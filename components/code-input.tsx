import { useState } from 'react';
import { StyleSheet, TextInput, View } from 'react-native';

import { color } from '../lib/theme';
import { Text } from './ui';

const LENGTH = 6;

export function CodeInput({
  value,
  onChange,
  onComplete,
}: {
  value: string;
  onChange: (code: string) => void;
  onComplete?: (code: string) => void;
}) {
  const [focused, setFocused] = useState(false);
  const next = Math.min(value.length, LENGTH - 1);
  return (
    <View style={styles.cells}>
      {Array.from({ length: LENGTH }, (_, i) => (
        <View key={i} style={[styles.cell, focused && i === next && styles.active]}>
          <Text variant="heading">{value[i] ?? ''}</Text>
        </View>
      ))}
      <TextInput
        aria-label="Code"
        value={value}
        onChangeText={(text) => {
          const code = text.replace(/\D/g, '').slice(0, LENGTH);
          onChange(code);
          if (code.length === LENGTH && code !== value) onComplete?.(code);
        }}
        inputMode="numeric"
        autoComplete="one-time-code"
        autoFocus
        caretHidden
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        style={styles.input}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  cells: { flexDirection: 'row', gap: 8 },
  cell: {
    flex: 1,
    height: 58,
    alignItems: 'center',
    justifyContent: 'center',
    borderRadius: 10,
    borderWidth: 1,
    borderColor: color.line,
    backgroundColor: color.surface,
  },
  active: { borderColor: color.leaf, borderWidth: 2 },
  input: { ...StyleSheet.absoluteFill, opacity: 0.01, fontSize: 16 },
});
