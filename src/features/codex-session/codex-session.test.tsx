import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { CodexSessionPanel } from './codex-session';

describe('CodexSessionPanel', () => {
  it('starts a contextual session without accepting paths or runtime options from the UI', async () => {
    const user = userEvent.setup();
    const startCodexSession = vi.fn().mockResolvedValue(session('active'));
    render(
      <CodexSessionPanel client={client({ startCodexSession })} initiativeId="initiative-1" />,
    );

    await user.click(await screen.findByRole('button', { name: 'Iniciar sessão Codex' }));

    expect(startCodexSession).toHaveBeenCalledWith('initiative-1');
    expect(
      await screen.findByText('Sessão Codex iniciada para esta worktree.'),
    ).toBeInTheDocument();
  });

  it('offers explicit cancellation only while the session is active', async () => {
    const user = userEvent.setup();
    const cancelCodexSession = vi.fn().mockResolvedValue(session('interrupted'));
    const view = render(
      <CodexSessionPanel
        client={client({
          getCodexSession: vi.fn().mockResolvedValue(session('active')),
          cancelCodexSession,
        })}
        initiativeId="initiative-1"
      />,
    );

    await user.click(
      await within(view.container).findByRole('button', { name: 'Interromper sessão' }),
    );

    await waitFor(() => expect(cancelCodexSession).toHaveBeenCalledWith('initiative-1'));
    expect(await screen.findByText('Sessão Codex interrompida com segurança.')).toBeInTheDocument();
  });
});

function client(overrides: Partial<React.ComponentProps<typeof CodexSessionPanel>['client']> = {}) {
  return {
    cancelCodexSession: vi.fn(),
    getCodexSession: vi.fn().mockResolvedValue(undefined),
    startCodexSession: vi.fn(),
    ...overrides,
  };
}

function session(status: 'active' | 'interrupted') {
  return {
    id: 'session-1',
    initiativeId: 'initiative-1',
    environmentId: 'environment-1',
    status,
    startedAtEpochMillis: 1,
    updatedAtEpochMillis: 1,
  };
}
