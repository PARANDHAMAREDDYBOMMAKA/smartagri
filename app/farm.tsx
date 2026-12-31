import { useMutation } from '@tanstack/react-query';
import { useRouter } from 'expo-router';
import { useState } from 'react';
import { StyleSheet, View } from 'react-native';

import { PlaceResults } from '../components/place-results';
import { Button, ErrorNote, Field, Page, Text } from '../components/ui';
import { currentPoint } from '../lib/location';
import type { Point } from '../lib/map';
import { usePlaceSearch } from '../lib/place-search';
import { useMe } from '../lib/session';
import { space } from '../lib/theme';

export default function FarmScreen() {
  const router = useRouter();
  const me = useMe().data;
  const [query, setQuery] = useState('');
  const search = usePlaceSearch(query);
  const openMap = ({ latitude, longitude }: Point) =>
    router.push({
      pathname: '/pin',
      params: { latitude: String(latitude), longitude: String(longitude) },
    });
  const locate = useMutation({ mutationFn: currentPoint, onSuccess: openMap });

  return (
    <Page onBack={me?.farm ? () => (router.canGoBack() ? router.back() : router.replace('/')) : undefined}>
      {me?.farm ? (
        <View style={styles.intro}>
          <Text variant="title">Change farm location</Text>
          <Text>Now: {me.farm.place}</Text>
        </View>
      ) : (
        <View style={styles.intro}>
          <Text variant="small">Step 1 of 2</Text>
          <Text variant="title">Welcome, {me?.name}. Where is your farm?</Text>
          <Text>Stand in your field and use your location, or search for your village.</Text>
        </View>
      )}
      <Button
        label="Use my current location"
        icon="crosshairs-gps"
        onPress={() => locate.mutate()}
        busy={locate.isPending}
      />
      <ErrorNote error={locate.error} />
      <Field
        label="Or type your village, town or pincode"
        value={query}
        onChangeText={setQuery}
        autoCorrect={false}
        hint={search.hint ?? (search.searching && !search.places ? 'Searching' : undefined)}
      />
      <ErrorNote error={search.error} />
      {search.places && <PlaceResults places={search.places} onChoose={openMap} />}
      <Text variant="small">Places and districts © OpenStreetMap contributors.</Text>
    </Page>
  );
}

const styles = StyleSheet.create({ intro: { gap: space.s, paddingTop: space.m } });
