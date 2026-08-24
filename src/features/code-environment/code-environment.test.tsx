import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { CodeEnvironmentWorkspace, type CodeEnvironmentClient } from './code-environment';

describe('CodeEnvironmentWorkspace', () => {
  it('requires an explicit preview confirmation before creating a worktree', async () => {
    const user = userEvent.setup();
    const confirmWorktreePreview = vi
      .fn<CodeEnvironmentClient['confirmWorktreePreview']>()
      .mockResolvedValue({
        id: 'environment-1',
        initiativeId: 'initiative-1',
        repositoryName: 'orbit',
        branch: 'orbit/initiative-1',
        state: 'clean',
      });
    render(<CodeEnvironmentWorkspace client={client(confirmWorktreePreview)} />);

    await screen.findByText('orbit · main · limpo');
    await user.click(screen.getByRole('button', { name: 'Preparar worktree' }));
    expect(confirmWorktreePreview).not.toHaveBeenCalled();

    await user.click(screen.getByRole('button', { name: 'Confirmar' }));
    expect(confirmWorktreePreview).toHaveBeenCalledWith({
      previewId: 'preview-1',
      initiativeId: 'initiative-1',
    });
    expect(
      await screen.findByText('Worktree criada e vinculada à iniciativa.'),
    ).toBeInTheDocument();
  });
});

function client(
  confirmWorktreePreview: CodeEnvironmentClient['confirmWorktreePreview'],
): CodeEnvironmentClient {
  return {
    connectCodeRepository: vi.fn(),
    confirmWorktreePreview,
    getCodeEnvironment: vi.fn().mockResolvedValue(undefined),
    getCodeRepository: vi.fn().mockResolvedValue({
      id: 'repository-1',
      projectId: 'project-1',
      name: 'orbit',
      branch: 'main',
      state: 'clean',
    }),
    listInitiatives: vi.fn().mockResolvedValue([
      {
        id: 'initiative-1',
        projectId: 'project-1',
        title: 'Worktree segura',
        objective: 'Isolar código',
        status: 'planned',
        updatedAtEpochMillis: 1,
      },
    ]),
    listProjects: vi
      .fn()
      .mockResolvedValue([
        { id: 'project-1', name: 'Orbit', status: 'active', updatedAtEpochMillis: 1 },
      ]),
    previewWorktreeCreation: vi.fn().mockResolvedValue({
      id: 'preview-1',
      action: 'create',
      branch: 'orbit/initiative-1',
      repositoryName: 'orbit',
      expiresAtEpochMillis: 2,
      state: 'clean',
    }),
    previewWorktreeRemoval: vi.fn(),
    runCodexAnalysis: vi.fn(),
    cancelCodexSession: vi.fn(),
    getCodexSession: vi.fn().mockResolvedValue(undefined),
    startCodexSession: vi.fn(),
  };
}
