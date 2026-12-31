import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { api } from './api';
import type { Ground, Price, Season, SoilReport, Task, Today } from './types';

const HOUR = 60 * 60_000;

export function useToday(enabled: boolean) {
  return useQuery({
    queryKey: ['guide', 'today'],
    queryFn: () => api.get<Today>('/today'),
    enabled,
    staleTime: 10 * 60_000,
    refetchInterval: 15 * 60_000,
  });
}

export const useSeason = () =>
  useQuery({
    queryKey: ['guide', 'season'],
    queryFn: () => api.get<Season>('/guide/season'),
    staleTime: 6 * HOUR,
  });

export const useTasks = () =>
  useQuery({
    queryKey: ['guide', 'tasks'],
    queryFn: () => api.get<Task[]>('/guide/tasks'),
    staleTime: HOUR,
  });

export const useSoil = () =>
  useQuery({
    queryKey: ['guide', 'soil'],
    queryFn: () => api.get<SoilReport>('/guide/soil'),
    staleTime: 24 * HOUR,
  });

export const usePrice = (crop: string) =>
  useQuery({
    queryKey: ['guide', 'price', crop.toLowerCase()],
    queryFn: () => api.get<Price>(`/guide/price?crop=${encodeURIComponent(crop)}`),
    enabled: crop.trim().length > 1,
    staleTime: 3 * HOUR,
  });

export function useGuideChange<Input>(change: (input: Input) => Promise<unknown>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (input: Input) => {
      await change(input);
      await client.invalidateQueries({ queryKey: ['guide'] });
    },
  });
}

export const useSaveGround = () =>
  useGuideChange((ground: Ground) => api.put('/guide/ground', ground));

export const useStartCrop = () =>
  useGuideChange((crop: { name: string; sownOn: string }) => api.put('/guide/crop', crop));

export const useMoveSowing = () =>
  useGuideChange((sownOn: string) => api.patch('/guide/crop', { sownOn }));

export const useStopCrop = () => useGuideChange<void>(() => api.delete('/guide/crop'));
