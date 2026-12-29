import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { api, ApiError } from './api';
import { tokenStore } from './token-store';
import type { Me } from './types';

async function loadMe() {
  try {
    return await api.get<Me>('/me');
  } catch (error) {
    if (error instanceof ApiError && error.isSignedOut) {
      await tokenStore.save(null);
      return null;
    }
    throw error;
  }
}

export function useMe() {
  return useQuery({ queryKey: ['me'], queryFn: loadMe, staleTime: 5 * 60_000 });
}

export function useSignIn<Input>(path: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (input: Input) => {
      const { token } = await api.post<{ token: string | null }>(path, input);
      await tokenStore.save(token);
      client.setQueryData(['me'], await api.get<Me>('/me'));
    },
  });
}

export function useSignOut<Input = void>(request: (input: Input) => Promise<unknown>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (input: Input) => {
      await request(input);
      await tokenStore.save(null);
      client.removeQueries({ predicate: (query) => query.queryKey[0] !== 'me' });
      client.setQueryData(['me'], null);
    },
  });
}
