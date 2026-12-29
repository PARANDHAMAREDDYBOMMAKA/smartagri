import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { api } from './api';
import type { ChatTurn } from './types';

const KEY = ['chat'];

export function useChat() {
  const client = useQueryClient();
  const chat = useQuery({
    queryKey: KEY,
    queryFn: () => api.get<ChatTurn[]>('/assistant/messages'),
    staleTime: Infinity,
  });
  const append = (turn: ChatTurn) =>
    client.setQueryData<ChatTurn[]>(KEY, (turns = []) => [...turns, turn]);
  const ask = useMutation({
    mutationFn: (text: string) => api.post<ChatTurn>('/assistant/messages', { text }),
    onMutate: async (text) => {
      await client.cancelQueries({ queryKey: KEY });
      const before = client.getQueryData<ChatTurn[]>(KEY) ?? [];
      append({ role: 'user', content: text });
      return before;
    },
    onSuccess: append,
    onError: (_error, _text, before) => client.setQueryData(KEY, before),
  });
  const startOver = useMutation({
    mutationFn: () => api.delete('/assistant/messages'),
    onSuccess: () => {
      ask.reset();
      client.setQueryData(KEY, []);
    },
  });
  return { chat, ask, startOver };
}
