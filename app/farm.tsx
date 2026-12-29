import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useRouter } from 'expo-router';
import { useState } from 'react';
import { StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';

import { PlaceResults } from '../components/place-results';
import { Button, ErrorNote, Field, Icon, Page, Text } from '../components/ui';
import { api } from '../lib/api';
import { findCurrentPlace } from '../lib/location';
import { usePlaceSearch } from '../lib/place-search';
import { useMe } from '../lib/session';
import { color, space } from '../lib/theme';
import type { Place } from '../lib/types';

function ChosenPlace({ place }: { place: Place }) {
  const [name, ...region] = place.place.split(', ');
  return (
    <Animated.View key={place.place} entering={FadeIn.duration(220)} style={styles.chosen}>
      <Icon name="map-marker" size={28} tint={color.leaf} />
      <View style={styles.flex}>
        <Text variant="heading">{name}</Text>
        <Text variant="small">{region.join(', ')}</Text>
      </View>
    </Animated.View>
  );
}

export default function FarmScreen() {
  const router = useRouter();
  const client = useQueryClient();
  const me = useMe().data;
  const [firstTime] = useState(!me?.farm);
  const [place, setPlace] = useState<Place | null>(me?.farm ?? null);
  const [query, setQuery] = useState('');
  const search = usePlaceSearch(query);

  const leave = () => (router.canGoBack() ? router.back() : router.replace('/'));
  const choose = (next: Place) => {
    setPlace(next);
    setQuery('');
  };
  const locate = useMutation({ mutationFn: findCurrentPlace, onSuccess: choose });
  const save = useMutation({
    mutationFn: async (farm: Place) => {
      await api.put('/farm', farm);
      client.removeQueries({ queryKey: ['weather'] });
      client.invalidateQueries({ queryKey: ['alerts'] });
      await client.invalidateQueries({ queryKey: ['me'] });
    },
    onSuccess: () => (firstTime ? router.replace('/alerts-setup') : leave()),
  });

  return (
    <Page onBack={firstTime ? undefined : leave}>
      {firstTime ? (
        <View style={styles.intro}>
          <Text variant="small">Step 1 of 2</Text>
          <Text variant="title">Welcome, {me?.name}. Where is your farm?</Text>
          <Text>We use this to show your weather and warn you about storms, heat and frost.</Text>
        </View>
      ) : (
        <Text variant="title">Change farm location</Text>
      )}
      <Button
        label="Use my current location"
        icon="crosshairs-gps"
        kind="secondary"
        onPress={() => locate.mutate()}
        busy={locate.isPending}
      />
      <ErrorNote error={locate.error} />
      <Field
        label="Or type your village, town or pincode"
        placeholder="Tenali or 522201"
        value={query}
        onChangeText={setQuery}
        autoCorrect={false}
        hint={search.hint ?? (search.searching && !search.places ? 'Searching' : undefined)}
      />
      <ErrorNote error={search.error} />
      {search.places && <PlaceResults places={search.places} onChoose={choose} />}
      {place && query === '' && (
        <>
          <ChosenPlace place={place} />
          <ErrorNote error={save.error} />
          <Button
            label={firstTime ? 'Continue' : 'Save farm'}
            onPress={() => save.mutate(place)}
            busy={save.isPending}
          />
        </>
      )}
      <Text variant="small">Places © OpenStreetMap contributors and India Post.</Text>
    </Page>
  );
}

const styles = StyleSheet.create({
  flex: { flex: 1 },
  intro: { gap: space.s, paddingTop: space.m },
  chosen: {
    flexDirection: 'row',
    gap: 12,
    alignItems: 'center',
    padding: space.m,
    borderRadius: 14,
    backgroundColor: color.surface,
  },
});
