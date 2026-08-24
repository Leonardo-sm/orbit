import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { describe, expect, it, vi } from 'vitest';

import type { CodeChatClient } from './code-chat-workspace';
import { CodeChatWorkspace } from './code-chat-workspace';

describe('CodeChatWorkspace', () => {
  it('opens the read-only main chat for an imported repository', async () => {
    const user = userEvent.setup();
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
    });
    render(
      <QueryClientProvider client={queryClient}>
        <CodeChatWorkspace client={client()} />
      </QueryClientProvider>,
    );

    expect(
      screen.getByRole('heading', { name: 'Converse com o código no contexto certo' }),
    ).toBeInTheDocument();
    await user.click(await screen.findByRole('button', { name: /orbit/i }));

    expect(await screen.findByText('Chat principal do Project')).toBeInTheDocument();
    expect(screen.getAllByText('Somente leitura')).not.toHaveLength(0);
    expect(screen.getByLabelText('Mensagem para o Orbit')).toBeEnabled();
  });
});

function client(): CodeChatClient {
  return {
    confirmRepositoryImport: vi.fn(),
    interruptRepositoryChat: vi.fn(),
    listCodeRepositories: vi.fn().mockResolvedValue([
      {
        id: 'repository-1',
        name: 'orbit',
        branch: 'main',
        state: 'clean',
      },
    ]),
    listRepositoryConversationMessages: vi.fn().mockResolvedValue([]),
    openRepositoryConversation: vi.fn().mockResolvedValue({
      id: 'conversation-1',
      scope: 'repository',
      targetId: 'repository-1',
      title: 'orbit · principal',
      modelId: 'gpt-5.6-sol',
      createdAtEpochMillis: 1,
      updatedAtEpochMillis: 1,
    }),
    previewRepositoryImport: vi.fn(),
    sendRepositoryChatMessage: vi.fn(),
    updateFreeConversationModel: vi.fn(),
  };
}
