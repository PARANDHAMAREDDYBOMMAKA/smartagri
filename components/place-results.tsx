import { Pressable, StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';

import { color, space } from '../lib/theme';
import type { Place } from '../lib/types';
import { Icon, Text } from './ui';

export function PlaceResults({
  places,
  onChoose,
}: {
  places: Place[];
  onChoose: (place: Place) => void;
}) {
  if (places.length === 0) {
    return <Text>No place found. Check the spelling, or try the pincode or nearest town.</Text>;
  }
  return (
    <Animated.View entering={FadeIn.duration(180)} style={styles.list}>
      {places.map((place, i) => {
        const [name, ...region] = place.place.split(', ');
        return (
          <Pressable
            key={place.place}
            role="button"
            onPress={() => onChoose(place)}
            style={({ pressed }) => [styles.row, i > 0 && styles.divided, pressed && styles.pressed]}
          >
            <Icon name="map-marker-outline" size={22} tint={color.leaf} />
            <View style={styles.name}>
              <Text variant="strong">{name}</Text>
              {region.length > 0 && <Text variant="small">{region.join(', ')}</Text>}
            </View>
          </Pressable>
        );
      })}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  list: { backgroundColor: color.surface, borderRadius: 14, overflow: 'hidden' },
  row: {
    flexDirection: 'row',
    gap: 12,
    paddingHorizontal: space.m,
    paddingVertical: 10,
    alignItems: 'center',
  },
  divided: { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: color.line },
  pressed: { backgroundColor: color.leafWash },
  name: { flex: 1 },
});
