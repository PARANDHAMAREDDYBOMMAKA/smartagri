import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useEffect, useState } from 'react';

import { api } from './api';
import type { Place } from './types';

const PAUSE_MS = 350;
const FEWEST_LETTERS = 3;
const PINCODE_DIGITS = 6;

function useSettled(value: string) {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), PAUSE_MS);
    return () => clearTimeout(timer);
  }, [value]);
  return settled;
}

function hintFor(text: string) {
  if (/^\d+$/.test(text)) {
    const missing = PINCODE_DIGITS - text.length;
    if (missing > 0) return `${missing} more ${missing === 1 ? 'digit' : 'digits'} to go`;
    return missing < 0 ? 'A pincode has 6 digits' : null;
  }
  return text.length < FEWEST_LETTERS ? 'Keep typing to see places' : null;
}

export function usePlaceSearch(input: string) {
  const text = input.trim().replace(/\s+/g, ' ');
  const settled = useSettled(text);
  const hint = text === '' ? null : hintFor(text);
  const ready = text !== '' && hint === null;
  const search = useQuery({
    queryKey: ['places', settled.toLowerCase()],
    queryFn: () => api.get<Place[]>(`/locations/search?q=${encodeURIComponent(settled)}`),
    enabled: ready && settled !== '' && hintFor(settled) === null,
    placeholderData: keepPreviousData,
    staleTime: Infinity,
  });
  return {
    hint,
    places: ready ? search.data : undefined,
    error: ready ? search.error : null,
    searching: ready && (search.isFetching || settled !== text),
  };
}
