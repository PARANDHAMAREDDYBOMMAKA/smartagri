import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { api } from './api';
import type { Chat, ChatTurn } from './types';

const CURRENT = ['chat', 'current'];
const PAST = ['chat', 'past'];

export function useChat() {
  const client = useQueryClient();
  const chat = useQuery({
    queryKey: CURRENT,
    queryFn: () => api.get<ChatTurn[]>('/assistant/messages'),
    staleTime: Infinity,
  });
  const append = (turn: ChatTurn) =>
    client.setQueryData<ChatTurn[]>(CURRENT, (turns = []) => [...turns, turn]);
  const ask = useMutation({
    mutationFn: (text: string) => api.post<ChatTurn>('/assistant/messages', { text }),
    onMutate: async (text) => {
      await client.cancelQueries({ queryKey: CURRENT });
      const before = client.getQueryData<ChatTurn[]>(CURRENT) ?? [];
      append({ role: 'user', content: text });
      return before;
    },
    onSuccess: (turn) => {
      append(turn);
      client.invalidateQueries({ queryKey: PAST });
    },
    onError: (_error, _text, before) => client.setQueryData(CURRENT, before),
  });
  const startNew = useMutation({
    mutationFn: () => api.delete('/assistant/messages'),
    onSuccess: () => {
      ask.reset();
      client.setQueryData(CURRENT, []);
      client.invalidateQueries({ queryKey: PAST });
    },
  });
  return { chat, ask, startNew };
}

export function usePastChats() {
  const client = useQueryClient();
  const chats = useQuery({ queryKey: PAST, queryFn: () => api.get<Chat[]>('/chats') });
  const open = useMutation({
    mutationFn: (id: string) => api.put<ChatTurn[]>(`/chats/${id}`, {}),
    onSuccess: (turns) => {
      client.setQueryData(CURRENT, turns);
      client.invalidateQueries({ queryKey: PAST });
    },
  });
  const remove = useMutation({
    mutationFn: (id: string) => api.delete(`/chats/${id}`),
    onSuccess: () => client.invalidateQueries({ queryKey: ['chat'] }),
  });
  return { chats, open, remove };
}
