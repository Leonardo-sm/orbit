import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { FreeChatWorkspace } from './free-chat';

describe('FreeChatWorkspace', () => {
  it('creates a chat and sends a message through the typed client', async () => {
    const user = userEvent.setup();
    const client = {
      createFreeConversation: vi.fn().mockResolvedValue({ id: 'chat-1', title: 'Novo chat' }),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn().mockResolvedValue([]),
      listFreeConversations: vi.fn().mockResolvedValue([]),
      sendFreeChatMessage: vi.fn().mockResolvedValue({
        status: 'completed',
        userMessage: { id: 'm1', author: 'user', content: 'Olá' },
        assistantMessage: { id: 'm2', author: 'assistant', content: 'Oi' },
      }),
    };
    render(<FreeChatWorkspace client={client} />);

    await user.type(await screen.findByLabelText('Mensagem para o Orbit'), 'Olá');
    await user.click(screen.getByRole('button', { name: 'Enviar' }));

    expect(client.createFreeConversation).toHaveBeenCalledWith('Olá');
    expect(client.sendFreeChatMessage).toHaveBeenCalledWith({
      conversationId: 'chat-1',
      content: 'Olá',
    });
    expect(await screen.findByText('Oi')).toBeInTheDocument();
  });

  it('uses a suggested starting point without sending it immediately', async () => {
    const user = userEvent.setup();
    const client = {
      createFreeConversation: vi.fn(),
      interruptFreeChat: vi.fn(),
      listFreeConversationMessages: vi.fn(),
      listFreeConversations: vi.fn().mockResolvedValue([]),
      sendFreeChatMessage: vi.fn(),
    };
    render(<FreeChatWorkspace client={client} />);

    await user.click(await screen.findByRole('button', { name: /Explorar uma ideia/ }));

    expect(screen.getByLabelText('Mensagem para o Orbit')).toHaveValue(
      'Quero explorar uma ideia: ',
    );
    expect(client.createFreeConversation).not.toHaveBeenCalled();
  });
});
