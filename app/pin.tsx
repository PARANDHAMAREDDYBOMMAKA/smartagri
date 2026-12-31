import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Redirect, useLocalSearchParams, useRouter } from 'expo-router';
import { useState } from 'react';
import { Pressable, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { MapPicker } from '../components/map-picker';
import { Button, column, ErrorNote, Icon, Text } from '../components/ui';
import { api } from '../lib/api';
import { placesNear } from '../lib/location';
import type { Point } from '../lib/map';
import { useMe } from '../lib/session';
import { color, space } from '../lib/theme';
import type { Place } from '../lib/types';

const OTHER_NAMES = 3;
const villageOf = (place: string) => place.split(', ')[0];

export default function PinScreen() {
  const router = useRouter();
  const client = useQueryClient();
  const insets = useSafeAreaInsets();
  const params = useLocalSearchParams<{ latitude?: string; longitude?: string }>();
  const [firstTime] = useState(!useMe().data?.farm);
  const [point, setPoint] = useState<Point>({
    latitude: Number(params.latitude),
    longitude: Number(params.longitude),
  });
  const [chosen, setChosen] = useState<string | null>(null);
  const near = useQuery({
    queryKey: ['near', point.latitude.toFixed(4), point.longitude.toFixed(4)],
    queryFn: () => placesNear(point),
    enabled: Number.isFinite(point.latitude) && Number.isFinite(point.longitude),
    placeholderData: (previous) => previous,
    staleTime: Infinity,
  });
  const save = useMutation({
    mutationFn: async (farm: Place) => {
      await api.put('/farm', farm);
      client.removeQueries({ queryKey: ['guide'] });
      await client.invalidateQueries({ queryKey: ['me'] });
    },
    onSuccess: () => router.dismissTo(firstTime ? '/alerts-setup' : '/'),
  });
  if (!Number.isFinite(point.latitude) || !Number.isFinite(point.longitude)) {
    return <Redirect href="/farm" />;
  }
  const names = near.data?.map((place) => place.place) ?? [];
  const name = chosen && names.includes(chosen) ? chosen : names[0];
  const others = names.filter((other) => other !== name).slice(0, OTHER_NAMES);

  return (
    <View style={styles.screen}>
      <MapPicker center={point} onMove={setPoint} />
      <Pressable
        role="button"
        aria-label="Go back"
        onPress={() => (router.canGoBack() ? router.back() : router.replace('/farm'))}
        style={[styles.back, { top: insets.top + 12 }]}
      >
        <Icon name="arrow-left" />
      </Pressable>
      <View style={[styles.sheet, { paddingBottom: insets.bottom + space.m }]}>
        <View style={[column, styles.content]}>
          <Text variant="small">Drag the map until the pin is on your field</Text>
          <View>
            <Text variant="heading">{name ? villageOf(name) : 'Finding the village'}</Text>
            {name && <Text variant="small">{name.split(', ').slice(1).join(', ')}</Text>}
          </View>
          {others.length > 0 && (
            <View style={styles.others}>
              <Text variant="small">Different village?</Text>
              {others.map((other) => (
                <Pressable
                  key={other}
                  role="button"
                  onPress={() => setChosen(other)}
                  style={({ pressed }) => [styles.other, pressed && styles.pressed]}
                >
                  <Text variant="small" style={styles.otherText}>
                    {villageOf(other)}
                  </Text>
                </Pressable>
              ))}
            </View>
          )}
          <ErrorNote error={near.error ?? save.error} />
          <Button
            label="Confirm location"
            onPress={() => name && save.mutate({ place: name, ...point })}
            busy={save.isPending}
          />
        </View>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: color.surface },
  back: {
    position: 'absolute',
    left: 14,
    width: 46,
    height: 46,
    borderRadius: 23,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: color.surface,
    boxShadow: '0 1px 4px rgba(0,0,0,0.25)',
  },
  sheet: {
    marginTop: -20,
    borderTopLeftRadius: 20,
    borderTopRightRadius: 20,
    backgroundColor: color.surface,
  },
  content: { paddingHorizontal: space.l, paddingTop: 18, gap: 12 },
  others: { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 8 },
  other: {
    minHeight: 36,
    justifyContent: 'center',
    paddingHorizontal: 12,
    borderRadius: 18,
    backgroundColor: color.leafWash,
  },
  pressed: { opacity: 0.6 },
  otherText: { color: color.leaf },
});
