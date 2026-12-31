import { Mukta_300Light } from '@expo-google-fonts/mukta/300Light';
import { Mukta_400Regular } from '@expo-google-fonts/mukta/400Regular';
import { Mukta_600SemiBold } from '@expo-google-fonts/mukta/600SemiBold';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { useFonts } from 'expo-font';
import { type ErrorBoundaryProps, Stack } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import { useEffect, useState } from 'react';
import { ActivityIndicator, StyleSheet, View } from 'react-native';

import { Button, ErrorNote, Text } from '../components/ui';
import { ApiError } from '../lib/api';
import { useMe } from '../lib/session';
import { color, space } from '../lib/theme';

const client = new QueryClient({
  defaultOptions: {
    queries: {
      retry: (count, error) => error instanceof ApiError && error.isOffline && count < 1,
    },
  },
});

function Waiting() {
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setSlow(true), 4000);
    return () => clearTimeout(timer);
  }, []);
  return (
    <View style={styles.center}>
      <ActivityIndicator size="large" color={color.leaf} />
      {slow && <Text style={styles.message}>Waking up the server. This can take a minute.</Text>}
    </View>
  );
}

function Screens() {
  const me = useMe();
  if (me.isPending) return <Waiting />;
  if (me.data === undefined) {
    return (
      <View style={styles.center}>
        <ErrorNote error={me.error} />
        <Button label="Try again" onPress={() => me.refetch()} busy={me.isFetching} />
      </View>
    );
  }
  const signedIn = me.data !== null;
  return (
    <Stack
      screenOptions={{
        headerShown: false,
        animation: 'slide_from_right',
        contentStyle: { backgroundColor: color.paper },
      }}
    >
      <Stack.Protected guard={signedIn} redirectTo="sign-in">
        <Stack.Screen name="index" options={{ animation: 'fade' }} />
        <Stack.Screen name="assistant" options={{ animation: 'slide_from_bottom' }} />
        <Stack.Screen name="chats" />
        <Stack.Screen name="crop" />
        <Stack.Screen name="settings" />
        <Stack.Screen name="farm" />
        <Stack.Screen name="pin" />
        <Stack.Screen name="alerts-setup" />
        <Stack.Screen name="whatsapp" />
      </Stack.Protected>
      <Stack.Protected guard={!signedIn} redirectTo="index">
        <Stack.Screen name="sign-in" options={{ animation: 'fade' }} />
        <Stack.Screen name="sign-up" />
        <Stack.Screen name="forgot-password" />
        <Stack.Screen name="code" />
      </Stack.Protected>
    </Stack>
  );
}

export function ErrorBoundary({ retry }: ErrorBoundaryProps) {
  return (
    <View style={styles.center}>
      <Text variant="heading">This screen could not open</Text>
      <Text style={styles.message}>
        Try again. If it keeps happening, close the app and open it again.
      </Text>
      <Button
        label="Try again"
        onPress={() => {
          client.clear();
          retry();
        }}
      />
    </View>
  );
}

export default function RootLayout() {
  const [loaded, fontError] = useFonts({ Mukta_300Light, Mukta_400Regular, Mukta_600SemiBold });
  if (!loaded && !fontError) return null;
  return (
    <QueryClientProvider client={client}>
      <StatusBar style="auto" />
      <Screens />
    </QueryClientProvider>
  );
}

const styles = StyleSheet.create({
  center: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    gap: space.l,
    padding: space.l,
    backgroundColor: color.paper,
  },
  message: { textAlign: 'center' },
});
