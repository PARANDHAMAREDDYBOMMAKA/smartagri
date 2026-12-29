import * as Location from 'expo-location';

import { api } from './api';
import type { Place } from './types';

async function currentPosition() {
  const { granted } = await Location.requestForegroundPermissionsAsync();
  if (!granted) {
    throw new Error(
      'Location is turned off for this app. Allow it in your settings, or search for your village below.',
    );
  }
  try {
    return await Location.getCurrentPositionAsync({ accuracy: Location.Accuracy.Balanced });
  } catch {
    throw new Error('Could not find your position. Turn on GPS, or search for your village below.');
  }
}

export async function findCurrentPlace() {
  const { latitude, longitude } = (await currentPosition()).coords;
  return api.get<Place>(`/locations/reverse?latitude=${latitude}&longitude=${longitude}`);
}
