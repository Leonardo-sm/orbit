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

    await client.createFreeConversation({ title: 'Ideias', modelId: 'gpt-5.6-sol' });
    await client.appendFreeConversationMessage({
      conversationId: 'conversation-1',
      author: 'user',
      content: 'Olá',
    });
    await client.updateFreeConversationModel({
      id: 'conversation-1',
      modelId: 'gpt-5.6-terra',
    });
    await client.previewDeleteFreeConversation('conversation-1');
    await client.deleteFreeConversation('conversation-1');

    expect(invokeCommand).toHaveBeenNthCalledWith(1, 'create_free_conversation', {
      input: { title: 'Ideias', modelId: 'gpt-5.6-sol' },
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(2, 'append_free_conversation_message', {
      input: { conversationId: 'conversation-1', author: 'user', content: 'Olá' },
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(3, 'update_free_conversation_model', {
      input: { id: 'conversation-1', modelId: 'gpt-5.6-terra' },
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(4, 'preview_delete_free_conversation', {
      id: 'conversation-1',
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(5, 'delete_free_conversation', {
      input: { id: 'conversation-1', confirmed: true },
    });
  });

  it('sends a free-chat turn through the native command boundary', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: { status: 'completed', userMessage: {}, assistantMessage: {} },
      meta: { contractVersion: 'v1' },
    });
    const eventChannel = { onmessage: () => undefined };
    const client = createOrbitClient(invokeCommand, () => eventChannel);

    await client.sendFreeChatMessage(
      { conversationId: 'conversation-1', content: 'Olá' },
      () => undefined,
    );

    expect(invokeCommand).toHaveBeenCalledWith('send_free_chat_message', {
      input: { conversationId: 'conversation-1', content: 'Olá' },
      onEvent: eventChannel,
    });
  });
  it('uses typed commands for Work and standalone Worktrees', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: {},
      meta: { contractVersion: 'v1' },
    });
    const client = createOrbitClient(invokeCommand);

    await client.createCodeWork({
      title: 'Passkeys',
      objective: 'Coordinate clients',
      workType: 'feature',
      projectIds: ['project-web', 'project-api'],
    });
    await client.previewProjectWorktree({
      projectId: 'project-web',
      title: 'Passkey UI',
      branch: '',
    });
    await client.openWorkConversation({ workId: 'work-1', modelId: 'gpt-5.6-sol' });

    expect(invokeCommand).toHaveBeenNthCalledWith(1, 'create_code_work', {
      input: {
        title: 'Passkeys',
        objective: 'Coordinate clients',
        workType: 'feature',
        projectIds: ['project-web', 'project-api'],
      },
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(2, 'preview_project_worktree', {
      input: { projectId: 'project-web', title: 'Passkey UI', branch: '' },
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(3, 'open_work_conversation', {
      input: { workId: 'work-1', modelId: 'gpt-5.6-sol' },
    });
  });

  it('uses a native event channel for writable worktree chat', async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      data: { status: 'completed', userMessage: {}, assistantMessage: {} },
      meta: { contractVersion: 'v1' },
    });
    const eventChannel = { onmessage: () => undefined };
    const client = createOrbitClient(invokeCommand, () => eventChannel);

    await client.sendWorktreeChatMessage(
      { conversationId: 'conversation-1', content: 'Implemente' },
      () => undefined,
    );

    expect(invokeCommand).toHaveBeenCalledWith('send_worktree_chat_message', {
      input: { conversationId: 'conversation-1', content: 'Implemente' },
      onEvent: eventChannel,
    });
  });
});
