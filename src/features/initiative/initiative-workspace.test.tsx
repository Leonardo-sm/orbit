import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { InitiativeWorkspace } from './initiative-workspace';

describe('InitiativeWorkspace', () => {
  it('saves a brief through the Orbit client', async () => {
    const user = userEvent.setup();
    const saveBrief = vi.fn().mockResolvedValue({
      initiativeId: 'initiative-1',
      scope: 'Alpha',
      outOfScope: '',
      acceptanceCriteria: '',
      risks: '',
      updatedAtEpochMillis: 1,
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={queryClient}>
        <InitiativeWorkspace
          client={{
            createTask: vi.fn(),
            getBrief: vi.fn().mockResolvedValue(undefined),
            listArtifacts: vi.fn().mockResolvedValue([]),
            listDecisions: vi.fn().mockResolvedValue([]),
            listInitiatives: vi.fn().mockResolvedValue([
              {
                id: 'initiative-1',
                projectId: 'project-1',
                title: 'Alpha',
                objective: 'Entregar',
                status: 'intake',
                updatedAtEpochMillis: 1,
              },
            ]),
            listProjects: vi
              .fn()
              .mockResolvedValue([
                { id: 'project-1', name: 'Orbit', status: 'active', updatedAtEpochMillis: 1 },
              ]),
            listTasks: vi.fn().mockResolvedValue([]),
            listTimeline: vi.fn().mockResolvedValue([]),
            recordArtifact: vi.fn(),
            recordDecision: vi.fn(),
            saveBrief,
            transitionTask: vi.fn(),
          }}
        />
      </QueryClientProvider>,
    );

    await screen.findByRole('heading', { name: 'Iniciativa' });
    await user.type(screen.getByLabelText('Escopo'), 'Alpha');
    await user.click(screen.getByRole('button', { name: 'Salvar brief' }));

    expect(saveBrief).toHaveBeenCalledWith({
      initiativeId: 'initiative-1',
      scope: 'Alpha',
      outOfScope: '',
      acceptanceCriteria: '',
      risks: '',
    });
  });
});
