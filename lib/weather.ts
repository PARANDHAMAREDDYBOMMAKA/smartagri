import type MaterialCommunityIcons from '@expo/vector-icons/MaterialCommunityIcons';
import type { ComponentProps } from 'react';

export type IconName = ComponentProps<typeof MaterialCommunityIcons>['name'];
export type Sky = 'clear' | 'cloudy' | 'rain' | 'night';

export function describe(code: number, isDay = true): { label: string; icon: IconName } {
  if (code === 0) {
    return isDay
      ? { label: 'Clear sky', icon: 'weather-sunny' }
      : { label: 'Clear night', icon: 'weather-night' };
  }
  if (code <= 2) {
    return {
      label: 'Partly cloudy',
      icon: isDay ? 'weather-partly-cloudy' : 'weather-night-partly-cloudy',
    };
  }
  if (code === 3) return { label: 'Cloudy', icon: 'weather-cloudy' };
  if (code <= 48) return { label: 'Fog', icon: 'weather-fog' };
  if (code <= 57) return { label: 'Drizzle', icon: 'weather-rainy' };
  if (code <= 67) return { label: 'Rain', icon: 'weather-pouring' };
  if (code <= 77) return { label: 'Snow', icon: 'weather-snowy' };
  if (code <= 82) return { label: 'Showers', icon: 'weather-pouring' };
  if (code <= 86) return { label: 'Snow showers', icon: 'weather-snowy' };
  return { label: 'Thunderstorm', icon: 'weather-lightning-rainy' };
}

export const isRaining = (code: number) => (code >= 51 && code <= 67) || (code >= 80 && code <= 82) || code >= 95;

export function skyFor(code: number, isDay: boolean): Sky {
  if (!isDay) return 'night';
  if (isRaining(code)) return 'rain';
  return code >= 3 ? 'cloudy' : 'clear';
}

function calendarDay(date: string) {
  const [year, month, day] = date.split('-').map(Number);
  return new Date(year, month - 1, day);
}

export function dayName(date: string, index: number, weekday: 'short' | 'long' = 'long') {
  if (index === 0) return 'Today';
  if (index === 1 && weekday === 'long') return 'Tomorrow';
  return calendarDay(date).toLocaleDateString('en-IN', { weekday });
}

export const shortDate = (date: string) =>
  calendarDay(date).toLocaleDateString('en-IN', { weekday: 'short', day: 'numeric', month: 'short' });

export const clock = (hour: number) => `${hour % 12 || 12} ${hour % 24 < 12 ? 'am' : 'pm'}`;

export const hourName = (time: string, index: number) =>
  index === 0 ? 'Now' : clock(Number(time.slice(11, 13)));
