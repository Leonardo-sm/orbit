import { describe, expect, it, vi } from 'vitest';

import { createOrbitClient } from './orbit-client';

describe('createOrbitClient', () => {
  it('returns data from a versioned core response', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: { applicationName: 'Orbit', ready: true },
      meta: { contractVersion: 'v1' },
    });
    const client = createOrbitClient(invokeCommand);

    await expect(client.getSystemStatus()).resolves.toEqual({
      applicationName: 'Orbit',
      ready: true,
    });
    expect(invokeCommand).toHaveBeenCalledWith('get_system_status');
  });

  it('converts an unknown transport failure into a safe error', async () => {
    const client = createOrbitClient(async () => Promise.reject(new Error('socket closed')));

    await expect(client.getSystemStatus()).rejects.toMatchObject({
      code: 'UNAVAILABLE',
      retryable: true,
    });
  });

  it('returns a runtime diagnostic from the core', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: {
        message: 'Runtime disponível.',
        runtime: 'codex',
        status: 'available',
        version: 'codex-cli 0.141.0',
      },
      meta: { contractVersion: 'v1' },
    });
    const client = createOrbitClient(invokeCommand);

    await expect(client.getRuntimeDiagnostics()).resolves.toMatchObject({
      runtime: 'codex',
      status: 'available',
    });
    expect(invokeCommand).toHaveBeenCalledWith('get_runtime_diagnostics');
  });

  it('uses only typed conversation commands for local free-chat history', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: { id: 'conversation-1', scope: 'free', title: 'Ideias' },
      meta: { contractVersion: 'v1' },
    });
    const client = createOrbitClient(invokeCommand);

    await client.createFreeConversation('Ideias');
    await client.appendFreeConversationMessage({
      conversationId: 'conversation-1',
      author: 'user',
      content: 'Olá',
    });

    expect(invokeCommand).toHaveBeenNthCalledWith(1, 'create_free_conversation', {
      input: { title: 'Ideias' },
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(2, 'append_free_conversation_message', {
      input: { conversationId: 'conversation-1', author: 'user', content: 'Olá' },
    });
  });

  it('sends a free-chat turn through the native command boundary', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: { status: 'completed', userMessage: {}, assistantMessage: {} },
      meta: { contractVersion: 'v1' },
    });
    const client = createOrbitClient(invokeCommand);

    await client.sendFreeChatMessage({ conversationId: 'conversation-1', content: 'Olá' });

    expect(invokeCommand).toHaveBeenCalledWith('send_free_chat_message', {
      input: { conversationId: 'conversation-1', content: 'Olá' },
    });
  });
});
