import * as Location from 'expo-location';

import { api } from './api';
import type { Point } from './map';
import type { Place } from './types';

export async function currentPoint(): Promise<Point> {
  const { granted } = await Location.requestForegroundPermissionsAsync();
  if (!granted) {
    throw new Error(
      'Location is turned off for this app. Allow it in your settings, or search for your village below.',
    );
  }
  try {
    const { coords } = await Location.getCurrentPositionAsync({
      accuracy: Location.Accuracy.Highest,
    });
    return { latitude: coords.latitude, longitude: coords.longitude };
  } catch {
    throw new Error('Could not find your position. Turn on GPS, or search for your village below.');
  }
}

export const placesNear = ({ latitude, longitude }: Point) =>
  api.get<Place[]>(`/locations/nearby?latitude=${latitude}&longitude=${longitude}`);
