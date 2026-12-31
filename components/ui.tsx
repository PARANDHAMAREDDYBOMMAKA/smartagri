import MaterialCommunityIcons from '@expo/vector-icons/MaterialCommunityIcons';
import * as Haptics from 'expo-haptics';
import { Children, type ReactNode, useState } from 'react';
import {
  ActivityIndicator,
  KeyboardAvoidingView,
  Platform,
  Pressable,
  ScrollView,
  StyleSheet,
  Switch,
  Text as NativeText,
  TextInput,
  type TextInputProps,
  type TextProps,
  View,
} from 'react-native';
import Animated, {
  FadeIn,
  FadeOut,
  LinearTransition,
  useAnimatedStyle,
  useSharedValue,
  withSpring,
} from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { color, font, maxWidth, space } from '../lib/theme';
import type { IconName } from '../lib/weather';

const variants = StyleSheet.create({
  title: { fontFamily: font.semibold, fontSize: 30, lineHeight: 38 },
  heading: { fontFamily: font.semibold, fontSize: 20, lineHeight: 28 },
  body: { fontFamily: font.regular, fontSize: 17, lineHeight: 26 },
  strong: { fontFamily: font.semibold, fontSize: 17, lineHeight: 26 },
  small: { fontFamily: font.regular, fontSize: 15, lineHeight: 22, color: color.muted },
});

export function Text({
  variant = 'body',
  style,
  ...props
}: TextProps & { variant?: keyof typeof variants }) {
  const heading = variant === 'title' || variant === 'heading';
  return (
    <NativeText
      role={heading ? 'heading' : undefined}
      style={[styles.text, variants[variant], style]}
      {...props}
    />
  );
}

export function Icon({
  name,
  size = 24,
  tint = color.ink,
}: {
  name: IconName;
  size?: number;
  tint?: string;
}) {
  return <MaterialCommunityIcons name={name} size={size} color={tint} aria-hidden />;
}

export function Page({
  children,
  hero,
  onBack,
}: {
  children: ReactNode;
  hero?: ReactNode;
  onBack?: () => void;
}) {
  const insets = useSafeAreaInsets();
  const paddingTop = hero ? space.l : insets.top + (onBack ? space.s : space.l);
  return (
    <KeyboardAvoidingView
      style={styles.page}
      behavior={Platform.OS === 'ios' ? 'padding' : undefined}
    >
      <ScrollView
        keyboardShouldPersistTaps="handled"
        contentInsetAdjustmentBehavior="never"
        contentContainerStyle={styles.pageScroll}
      >
        {hero}
        <View style={hero ? styles.sheet : undefined}>
          <View
            style={[styles.pageContent, { paddingTop, paddingBottom: insets.bottom + space.xl }]}
          >
            {onBack && (
              <Pressable onPress={onBack} role="button" aria-label="Go back" style={styles.back}>
                <Icon name="arrow-left" />
              </Pressable>
            )}
            {children}
          </View>
        </View>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

const AnimatedPressable = Animated.createAnimatedComponent(Pressable);

const buttonTints = {
  primary: color.surface,
  secondary: color.leaf,
  danger: color.danger,
  link: color.leaf,
};

export function Button({
  label,
  onPress,
  kind = 'primary',
  icon,
  busy = false,
}: {
  label: string;
  onPress: () => void;
  kind?: keyof typeof buttonTints;
  icon?: IconName;
  busy?: boolean;
}) {
  const scale = useSharedValue(1);
  const pressStyle = useAnimatedStyle(() => ({ transform: [{ scale: scale.value }] }));
  const tint = buttonTints[kind];
  return (
    <AnimatedPressable
      role="button"
      aria-busy={busy}
      disabled={busy}
      onPressIn={() => {
        scale.set(withSpring(0.98, { duration: 200 }));
      }}
      onPressOut={() => {
        scale.set(withSpring(1, { duration: 300 }));
      }}
      onPress={() => {
        if (Platform.OS !== 'web') Haptics.selectionAsync().catch(() => {});
        onPress();
      }}
      style={[styles.button, styles[kind], pressStyle]}
    >
      {busy ? (
        <ActivityIndicator color={tint} />
      ) : (
        <>
          {icon && <Icon name={icon} size={21} tint={tint} />}
          <Text variant="strong" style={{ color: tint }}>
            {label}
          </Text>
        </>
      )}
    </AnimatedPressable>
  );
}

export function Field({
  label,
  hint,
  icon,
  secret = false,
  ...props
}: TextInputProps & { label: string; hint?: string; icon?: IconName; secret?: boolean }) {
  const [focused, setFocused] = useState(false);
  const [hidden, setHidden] = useState(secret);
  return (
    <View style={styles.field}>
      <Text variant="small" style={styles.fieldLabel}>
        {label}
      </Text>
      <View style={[styles.inputRow, focused && styles.inputFocused]}>
        {icon && (
          <View style={styles.inputIcon}>
            <Icon name={icon} size={21} tint={focused ? color.leaf : color.muted} />
          </View>
        )}
        <TextInput
          aria-label={label}
          placeholderTextColor={color.muted}
          style={styles.input}
          {...props}
          secureTextEntry={hidden}
          onFocus={(event) => {
            setFocused(true);
            props.onFocus?.(event);
          }}
          onBlur={(event) => {
            setFocused(false);
            props.onBlur?.(event);
          }}
        />
        {secret && (
          <Pressable
            role="button"
            aria-label={hidden ? 'Show password' : 'Hide password'}
            onPress={() => setHidden(!hidden)}
            style={styles.reveal}
          >
            <Icon name={hidden ? 'eye-outline' : 'eye-off-outline'} size={22} tint={color.muted} />
          </Pressable>
        )}
      </View>
      {hint && <Text variant="small">{hint}</Text>}
    </View>
  );
}

export function Card({ title, children }: { title?: ReactNode; children: ReactNode }) {
  return (
    <View style={styles.card}>
      {typeof title === 'string' ? <Text variant="heading">{title}</Text> : title}
      {children}
    </View>
  );
}

export function Chips<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: { value: T; label: string }[];
  value: string | null;
  onChange: (value: T | null) => void;
}) {
  return (
    <View style={styles.field} role="radiogroup" aria-label={label}>
      <Text variant="small" style={styles.fieldLabel}>
        {label}
      </Text>
      <View style={styles.chips}>
        {options.map((option) => {
          const picked = option.value === value;
          return (
            <Pressable
              key={option.value}
              role="radio"
              aria-checked={picked}
              onPress={() => onChange(picked ? null : option.value)}
              style={[styles.chip, picked && styles.chipPicked]}
            >
              <Text style={picked && styles.chipPickedText}>{option.label}</Text>
            </Pressable>
          );
        })}
      </View>
    </View>
  );
}

export function Loading({ label }: { label: string }) {
  return (
    <View style={styles.loading}>
      <ActivityIndicator size="small" color={color.leaf} />
      <Text variant="small" style={styles.rowText}>
        {label}
      </Text>
    </View>
  );
}

export function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <View style={styles.group}>
      <Text variant="heading">{title}</Text>
      <View style={styles.rows}>
        {Children.toArray(children).map((child, i) => (
          <View key={i} style={i > 0 && styles.divided}>
            {child}
          </View>
        ))}
      </View>
    </View>
  );
}

function RowText({ label, detail, tint }: { label: string; detail?: string; tint?: string }) {
  return (
    <View style={styles.rowText}>
      <Text style={tint ? { color: tint } : undefined}>{label}</Text>
      {detail ? <Text variant="small">{detail}</Text> : null}
    </View>
  );
}

export function Row({
  label,
  detail,
  onPress,
  busy = false,
  danger = false,
  opens = false,
}: {
  label: string;
  detail?: string;
  onPress?: () => void;
  busy?: boolean;
  danger?: boolean;
  opens?: boolean;
}) {
  if (!onPress) {
    return (
      <View style={styles.row}>
        <RowText label={label} detail={detail} />
      </View>
    );
  }
  return (
    <Pressable
      role="button"
      aria-busy={busy}
      disabled={busy}
      onPress={onPress}
      style={({ pressed }) => [styles.row, pressed && styles.rowPressed]}
    >
      <RowText label={label} detail={detail} tint={danger ? color.danger : undefined} />
      {busy && <ActivityIndicator color={color.leaf} />}
      {opens && !busy && <Icon name="chevron-right" tint={color.muted} />}
    </Pressable>
  );
}

const webSwitch = Platform.OS === 'web' ? { activeThumbColor: color.surface } : {};

export function ToggleRow({
  label,
  detail,
  value,
  onChange,
}: {
  label: string;
  detail: string;
  value: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <View style={styles.row}>
      <RowText label={label} detail={detail} />
      <Switch
        aria-label={label}
        value={value}
        onValueChange={onChange}
        trackColor={{ true: color.leaf, false: color.line }}
        thumbColor={color.surface}
        {...webSwitch}
      />
    </View>
  );
}

export function ErrorNote({ error }: { error: Error | null | undefined }) {
  if (!error) return null;
  return (
    <Animated.View
      entering={FadeIn.duration(180)}
      exiting={FadeOut.duration(120)}
      layout={LinearTransition}
      role="alert"
      style={styles.error}
    >
      <Icon name="alert-circle-outline" tint={color.danger} />
      <Text style={styles.errorText}>{error.message}</Text>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  text: { color: color.ink },
  page: { flex: 1, backgroundColor: color.paper },
  pageScroll: { flexGrow: 1 },
  sheet: {
    marginTop: -24,
    borderTopLeftRadius: 24,
    borderTopRightRadius: 24,
    backgroundColor: color.paper,
  },
  pageContent: {
    width: '100%',
    maxWidth: 480,
    alignSelf: 'center',
    paddingHorizontal: space.l,
    gap: 20,
  },
  back: { width: 44, height: 44, marginLeft: -10, alignItems: 'center', justifyContent: 'center' },
  button: {
    minHeight: 52,
    borderRadius: 26,
    paddingHorizontal: space.l,
    flexDirection: 'row',
    gap: space.s,
    alignItems: 'center',
    justifyContent: 'center',
  },
  primary: { backgroundColor: color.leaf },
  secondary: { backgroundColor: color.leafWash },
  danger: { backgroundColor: color.dangerWash },
  link: { backgroundColor: 'transparent', minHeight: 44 },
  field: { gap: 6 },
  fieldLabel: { fontFamily: font.semibold, color: color.ink },
  inputRow: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: color.surface,
    borderWidth: 1,
    borderColor: color.line,
    borderRadius: 10,
  },
  inputFocused: { borderColor: color.leaf },
  inputIcon: { paddingLeft: 14 },
  input: {
    flex: 1,
    minWidth: 0,
    minHeight: 50,
    paddingHorizontal: 14,
    fontFamily: font.regular,
    fontSize: 17,
    color: color.ink,
    ...Platform.select({ web: { outlineStyle: 'none' } as object }),
  },
  reveal: { width: 48, height: 48, alignItems: 'center', justifyContent: 'center' },
  card: { gap: 14, padding: 18, borderRadius: 16, backgroundColor: color.surface },
  chips: { flexDirection: 'row', flexWrap: 'wrap', gap: space.s },
  chip: {
    minHeight: 42,
    justifyContent: 'center',
    paddingHorizontal: 14,
    borderRadius: 10,
    borderWidth: 1,
    borderColor: color.line,
  },
  chipPicked: { backgroundColor: color.leafWash, borderColor: color.leaf },
  chipPickedText: { fontFamily: font.semibold, color: color.leaf },
  loading: { flexDirection: 'row', alignItems: 'center', gap: 10, minHeight: 32 },
  group: { gap: 12 },
  rows: { backgroundColor: color.surface, borderRadius: 14, overflow: 'hidden' },
  row: {
    minHeight: 56,
    flexDirection: 'row',
    alignItems: 'center',
    gap: space.m,
    paddingHorizontal: space.m,
    paddingVertical: 10,
  },
  rowPressed: { backgroundColor: color.leafWash },
  rowText: { flex: 1 },
  divided: { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: color.line },
  error: {
    flexDirection: 'row',
    gap: space.s,
    padding: space.m,
    borderRadius: 10,
    backgroundColor: color.dangerWash,
  },
  errorText: { flex: 1, color: color.danger },
});

export const column = StyleSheet.create({
  center: { width: '100%', maxWidth, alignSelf: 'center' },
}).center;
