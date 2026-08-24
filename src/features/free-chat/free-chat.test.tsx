import { render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import type { FreeChatStreamEvent } from '@/app/orbit-client';
import { HomePage } from '@/pages/home/home-page';

function renderHomePage(client: Parameters<typeof HomePage>[0]['client']) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });

  return render(
    <QueryClientProvider client={queryClient}>
      <HomePage client={client} />
    </QueryClientProvider>,
  );
}

describe('HomePage', () => {
  it('creates a chat and sends a message through the typed client', async () => {
    const user = userEvent.setup();
    const client = {
      createFreeConversation: vi.fn().mockResolvedValue({ id: 'chat-1', title: 'Novo chat' }),
      deleteFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn().mockResolvedValue([]),
      listFreeConversations: vi.fn().mockResolvedValue([]),
      previewDeleteFreeConversation: vi.fn(),
      sendFreeChatMessage: vi.fn().mockResolvedValue({
        status: 'completed',
        userMessage: { id: 'm1', author: 'user', content: 'Olá' },
        assistantMessage: { id: 'm2', author: 'assistant', content: 'Oi' },
      }),
      updateFreeConversationModel: vi.fn(),
    };
    renderHomePage(client);

    await user.type(await screen.findByLabelText('Mensagem para o Orbit'), 'Olá');
    await user.click(screen.getByRole('button', { name: 'Enviar' }));

    expect(client.createFreeConversation).toHaveBeenCalledWith({
      title: 'Olá',
      modelId: 'gpt-5.6-sol',
    });
    expect(client.sendFreeChatMessage).toHaveBeenCalledWith(
      {
        conversationId: 'chat-1',
        content: 'Olá',
      },
      expect.any(Function),
    );
    expect(await screen.findByText('Oi')).toBeInTheDocument();
    expect(screen.getByRole('combobox', { name: 'Modelo do Codex' })).toHaveTextContent(
      'GPT-5.6 Sol',
    );
  });

  it('renders reasoning and answer deltas before the turn completes', async () => {
    const user = userEvent.setup();
    let finishTurn!: (value: {
      status: 'completed';
      userMessage: {
        id: string;
        conversationId: string;
        author: 'user';
        content: string;
        sequence: number;
        createdAtEpochMillis: number;
      };
      assistantMessage: {
        id: string;
        conversationId: string;
        author: 'assistant';
        content: string;
        sequence: number;
        createdAtEpochMillis: number;
      };
    }) => void;
    const turn = new Promise<Parameters<typeof finishTurn>[0]>((resolve) => {
      finishTurn = resolve;
    });
    const client = {
      createFreeConversation: vi.fn().mockResolvedValue({ id: 'chat-1', title: 'Novo chat' }),
      deleteFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn().mockResolvedValue([]),
      listFreeConversations: vi.fn().mockResolvedValue([]),
      previewDeleteFreeConversation: vi.fn(),
      sendFreeChatMessage: vi.fn(
        (
          _input: { conversationId: string; content: string },
          onEvent: (event: FreeChatStreamEvent) => void,
        ) => {
          onEvent({
            conversationId: 'chat-1',
            kind: 'reasoning_delta',
            delta: 'Verificando o contexto',
            occurredAtEpochMillis: 1,
          });
          onEvent({
            conversationId: 'chat-1',
            kind: 'answer_delta',
            delta: 'Resposta parcial',
            occurredAtEpochMillis: 2,
          });
          return turn;
        },
      ),
      updateFreeConversationModel: vi.fn(),
    };
    renderHomePage(client);

    await user.type(await screen.findByLabelText('Mensagem para o Orbit'), 'Olá');
    await user.click(screen.getByRole('button', { name: 'Enviar' }));

    expect(await screen.findByText('Verificando o contexto')).toBeInTheDocument();
    expect(await screen.findByText('Resposta parcial')).toBeInTheDocument();

    finishTurn({
      status: 'completed',
      userMessage: {
        id: 'm1',
        conversationId: 'chat-1',
        author: 'user',
        content: 'Olá',
        sequence: 1,
        createdAtEpochMillis: 1,
      },
      assistantMessage: {
        id: 'm2',
        conversationId: 'chat-1',
        author: 'assistant',
        content: 'Resposta parcial',
        sequence: 2,
        createdAtEpochMillis: 2,
      },
    });
    await waitFor(() => expect(screen.getByRole('button', { name: 'Enviar' })).toBeInTheDocument());
    expect(screen.getByText('Resposta parcial')).toBeInTheDocument();
  });

  it('allows selecting another available Codex model', async () => {
    const user = userEvent.setup();
    const client = {
      createFreeConversation: vi.fn(),
      deleteFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn(),
      listFreeConversations: vi.fn().mockResolvedValue([]),
      previewDeleteFreeConversation: vi.fn(),
      sendFreeChatMessage: vi.fn(),
      updateFreeConversationModel: vi.fn(),
    };
    renderHomePage(client);

    await user.click(await screen.findByRole('combobox', { name: 'Modelo do Codex' }));
    await user.click(screen.getByRole('option', { name: 'GPT-5.6 Terra' }));

    expect(screen.getByRole('combobox', { name: 'Modelo do Codex' })).toHaveTextContent(
      'GPT-5.6 Terra',
    );
  });

  it('uses a suggested starting point without sending it immediately', async () => {
    const user = userEvent.setup();
    const client = {
      createFreeConversation: vi.fn(),
      deleteFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn(),
      listFreeConversations: vi.fn().mockResolvedValue([]),
      previewDeleteFreeConversation: vi.fn(),
      sendFreeChatMessage: vi.fn(),
      updateFreeConversationModel: vi.fn(),
    };
    renderHomePage(client);

    await user.click(await screen.findByRole('button', { name: /Explorar uma ideia/ }));

    expect(screen.getByLabelText('Mensagem para o Orbit')).toHaveValue(
      'Quero explorar uma ideia: ',
    );
    expect(client.createFreeConversation).not.toHaveBeenCalled();
  });

  it('restores and persists the selected model for each conversation', async () => {
    const user = userEvent.setup();
    const conversations = [
      {
        id: 'chat-1',
        scope: 'free' as const,
        title: 'Primeiro chat',
        modelId: 'gpt-5.6-sol',
        createdAtEpochMillis: 1,
        updatedAtEpochMillis: 1,
      },
      {
        id: 'chat-2',
        scope: 'free' as const,
        title: 'Segundo chat',
        modelId: 'gpt-5.6-luna',
        createdAtEpochMillis: 2,
        updatedAtEpochMillis: 2,
      },
    ];
    const client = {
      createFreeConversation: vi.fn(),
      deleteFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn().mockResolvedValue([]),
      listFreeConversations: vi.fn().mockResolvedValue(conversations),
      previewDeleteFreeConversation: vi.fn(),
      sendFreeChatMessage: vi.fn(),
      updateFreeConversationModel: vi
        .fn()
        .mockImplementation(({ id, modelId }: { id: string; modelId: string }) =>
          Promise.resolve({
            ...conversations.find((conversation) => conversation.id === id)!,
            modelId,
          }),
        ),
    };
    renderHomePage(client);

    await user.click(await screen.findByRole('button', { name: /Primeiro chat/ }));
    expect(screen.getByRole('combobox', { name: 'Modelo do Codex' })).toHaveTextContent(
      'GPT-5.6 Sol',
    );
    await user.click(screen.getByRole('combobox', { name: 'Modelo do Codex' }));
    await user.click(screen.getByRole('option', { name: 'GPT-5.6 Terra' }));
    await waitFor(() =>
      expect(client.updateFreeConversationModel).toHaveBeenCalledWith({
        id: 'chat-1',
        modelId: 'gpt-5.6-terra',
      }),
    );

    await user.click(screen.getByRole('button', { name: /Segundo chat/ }));
    expect(screen.getByRole('combobox', { name: 'Modelo do Codex' })).toHaveTextContent(
      'GPT-5.6 Luna',
    );
  });

  it('previews and confirms deletion of a conversation', async () => {
    const user = userEvent.setup();
    const conversation = {
      id: 'chat-1',
      scope: 'free' as const,
      title: 'Chat descartável',
      modelId: 'gpt-5.6-sol',
      createdAtEpochMillis: 1,
      updatedAtEpochMillis: 1,
    };
    const client = {
      createFreeConversation: vi.fn(),
      deleteFreeConversation: vi.fn().mockResolvedValue({ id: conversation.id }),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn().mockResolvedValue([]),
      listFreeConversations: vi.fn().mockResolvedValue([conversation]),
      previewDeleteFreeConversation: vi.fn().mockResolvedValue({
        id: conversation.id,
        title: conversation.title,
        messageCount: 3,
      }),
      sendFreeChatMessage: vi.fn(),
      updateFreeConversationModel: vi.fn(),
    };
    renderHomePage(client);

    await user.click(await screen.findByRole('button', { name: /Chat descartável/ }));
    await user.click(screen.getByRole('button', { name: 'Excluir conversa' }));
    expect(await screen.findByText(/Mensagens registradas: 3/)).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Excluir conversa' }));

    await waitFor(() => expect(client.deleteFreeConversation).toHaveBeenCalledWith('chat-1'));
    expect(await screen.findByText('O que vamos colocar em órbita?')).toBeInTheDocument();
  });

  it('renders persisted assistant responses as Markdown', async () => {
    const user = userEvent.setup();
    const client = {
      createFreeConversation: vi.fn(),
      deleteFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn().mockResolvedValue([
        {
          id: 'message-1',
          conversationId: 'chat-1',
          author: 'assistant' as const,
          content: 'Resposta com **ênfase**.',
          sequence: 1,
          createdAtEpochMillis: 1,
        },
      ]),
      listFreeConversations: vi.fn().mockResolvedValue([
        {
          id: 'chat-1',
          scope: 'free' as const,
          title: 'Markdown',
          modelId: 'gpt-5.6-sol',
          createdAtEpochMillis: 1,
          updatedAtEpochMillis: 1,
        },
      ]),
      previewDeleteFreeConversation: vi.fn(),
      sendFreeChatMessage: vi.fn(),
      updateFreeConversationModel: vi.fn(),
    };
    renderHomePage(client);

    await user.click(await screen.findByRole('button', { name: /Markdown/ }));
    expect(await screen.findByText('ênfase')).toHaveProperty('tagName', 'STRONG');
  });
});
