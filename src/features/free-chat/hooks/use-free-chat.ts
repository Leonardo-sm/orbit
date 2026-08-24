import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useCallback, useEffect, useRef, useState } from 'react';

import type {
  FreeChatStreamEvent,
  FreeConversation,
  FreeConversationMessage,
} from '@/app/orbit-client';

import type { FreeChatClient } from '../free-chat-client';

const freeChatKeys = {
  conversations: ['free-chat', 'conversations'] as const,
  messages: (conversationId: string) =>
    ['free-chat', 'conversations', conversationId, 'messages'] as const,
};
const emptyMessages: FreeConversationMessage[] = [];

type SendMessageInput = {
  content: string;
  conversationId: string;
};

export type FreeChatStreamState = {
  answer: string;
  conversationId?: string;
  phase: 'idle' | 'starting' | 'reasoning' | 'answering' | 'interrupted' | 'failed';
  reasoning: string;
};

const initialStreamState: FreeChatStreamState = {
  answer: '',
  phase: 'idle',
  reasoning: '',
};

export function useFreeConversations(client: Pick<FreeChatClient, 'listFreeConversations'>) {
  return useQuery({
    queryKey: freeChatKeys.conversations,
    queryFn: () => client.listFreeConversations(),
  });
}

export function useFreeConversationMessages(
  client: Pick<FreeChatClient, 'listFreeConversationMessages'>,
  conversationId: string | undefined,
  shouldLoad: boolean,
) {
  return useQuery({
    enabled: Boolean(conversationId) && shouldLoad,
    queryKey: freeChatKeys.messages(conversationId ?? 'new'),
    queryFn: () => client.listFreeConversationMessages(conversationId as string),
  });
}

export function useCreateFreeConversation(client: Pick<FreeChatClient, 'createFreeConversation'>) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (input: { title: string; modelId: string }) => client.createFreeConversation(input),
    onSuccess: (conversation) => {
      queryClient.setQueryData(
        freeChatKeys.conversations,
        (current: (typeof conversation)[] = []) => [
          conversation,
          ...current.filter((item) => item.id !== conversation.id),
        ],
      );
    },
  });
}

export function useUpdateFreeConversationModel(
  client: Pick<FreeChatClient, 'updateFreeConversationModel'>,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { id: string; modelId: string }) =>
      client.updateFreeConversationModel(input),
    onMutate: async ({ id, modelId }) => {
      await queryClient.cancelQueries({ queryKey: freeChatKeys.conversations });
      const previous = queryClient.getQueryData<FreeConversation[]>(freeChatKeys.conversations);
      queryClient.setQueryData<FreeConversation[]>(freeChatKeys.conversations, (current = []) =>
        current.map((item) => (item.id === id ? { ...item, modelId } : item)),
      );
      return { previous };
    },
    onError: (_error, _input, context) => {
      if (context?.previous) {
        queryClient.setQueryData(freeChatKeys.conversations, context.previous);
      }
    },
    onSuccess: (conversation) => {
      queryClient.setQueryData<FreeConversation[]>(freeChatKeys.conversations, (current = []) =>
        current.map((item) => (item.id === conversation.id ? conversation : item)),
      );
    },
  });
}

export function usePreviewDeleteFreeConversation(
  client: Pick<FreeChatClient, 'previewDeleteFreeConversation'>,
) {
  return useMutation({
    mutationFn: (conversationId: string) => client.previewDeleteFreeConversation(conversationId),
  });
}

export function useDeleteFreeConversation(client: Pick<FreeChatClient, 'deleteFreeConversation'>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (conversationId: string) => client.deleteFreeConversation(conversationId),
    onSuccess: ({ id }) => {
      queryClient.setQueryData<FreeConversation[]>(freeChatKeys.conversations, (current = []) =>
        current.filter((item) => item.id !== id),
      );
      queryClient.removeQueries({ queryKey: freeChatKeys.messages(id) });
    },
  });
}

export function useSendFreeChatMessage(client: Pick<FreeChatClient, 'sendFreeChatMessage'>) {
  const queryClient = useQueryClient();
  const [stream, setStream] = useState<FreeChatStreamState>(initialStreamState);
  const pendingDeltas = useRef({ answer: '', reasoning: '' });
  const flushTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const flushDeltas = useCallback(() => {
    if (flushTimer.current) clearTimeout(flushTimer.current);
    flushTimer.current = undefined;
    const deltas = pendingDeltas.current;
    pendingDeltas.current = { answer: '', reasoning: '' };
    if (!deltas.answer && !deltas.reasoning) return;
    setStream((current) => ({
      ...current,
      answer: current.answer + deltas.answer,
      phase: deltas.answer ? 'answering' : 'reasoning',
      reasoning: current.reasoning + deltas.reasoning,
    }));
  }, []);

  const receiveStreamEvent = useCallback(
    (event: FreeChatStreamEvent) => {
      if (event.kind === 'reasoning_delta' || event.kind === 'answer_delta') {
        const target = event.kind === 'answer_delta' ? 'answer' : 'reasoning';
        pendingDeltas.current[target] += event.delta ?? '';
        if (!flushTimer.current) {
          flushTimer.current = setTimeout(flushDeltas, 32);
        }
        return;
      }
      flushDeltas();
      if (event.kind === 'interrupted' || event.kind === 'failed') {
        const phase = event.kind === 'failed' ? 'failed' : 'interrupted';
        setStream((current) => ({ ...current, phase }));
      }
    },
    [flushDeltas],
  );

  useEffect(
    () => () => {
      if (flushTimer.current) clearTimeout(flushTimer.current);
    },
    [],
  );

  const mutation = useMutation({
    mutationFn: (input: SendMessageInput) => client.sendFreeChatMessage(input, receiveStreamEvent),
    onMutate: async ({ content, conversationId }) => {
      if (flushTimer.current) clearTimeout(flushTimer.current);
      flushTimer.current = undefined;
      pendingDeltas.current = { answer: '', reasoning: '' };
      setStream({ answer: '', conversationId, phase: 'starting', reasoning: '' });
      const queryKey = freeChatKeys.messages(conversationId);
      await queryClient.cancelQueries({ queryKey });
      const previousMessages = queryClient.getQueryData<FreeConversationMessage[]>(queryKey) ?? [];
      const pendingMessage: FreeConversationMessage = {
        id: `pending-${crypto.randomUUID()}`,
        conversationId,
        author: 'user',
        content,
        sequence: previousMessages.length + 1,
        createdAtEpochMillis: Date.now(),
      };

      queryClient.setQueryData<FreeConversationMessage[]>(queryKey, [
        ...previousMessages,
        pendingMessage,
      ]);

      return { pendingMessageId: pendingMessage.id, previousMessages, queryKey };
    },
    onError: (_error, _input, context) => {
      flushDeltas();
      setStream((current) => ({ ...current, phase: 'failed' }));
      if (context) {
        queryClient.setQueryData(context.queryKey, context.previousMessages);
      }
    },
    onSuccess: async (turn, _input, context) => {
      if (!context) return;

      flushDeltas();
      await queryClient.cancelQueries({ queryKey: context.queryKey });
      queryClient.setQueryData<FreeConversationMessage[]>(context.queryKey, (current = []) => [
        ...current.filter((message) => message.id !== context.pendingMessageId),
        turn.userMessage,
        ...(turn.assistantMessage ? [turn.assistantMessage] : []),
      ]);
      setStream((current) =>
        turn.status === 'completed' ? initialStreamState : { ...current, phase: 'interrupted' },
      );
    },
  });

  return { ...mutation, stream };
}

export function useInterruptFreeChat(client: Pick<FreeChatClient, 'interruptFreeChat'>) {
  return useMutation({
    mutationFn: (conversationId: string) => client.interruptFreeChat(conversationId),
  });
}

export { emptyMessages };
