import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { ProjectWorkspace } from './project-workspace';

describe('ProjectWorkspace', () => {
  it('creates an initiative for the selected project through the client', async () => {
    const user = userEvent.setup();
    const createInitiative = vi.fn().mockResolvedValue({
      id: 'initiative-1',
      projectId: 'project-1',
      title: 'Alpha',
      objective: 'Ship it',
      status: 'intake',
      updatedAtEpochMillis: 1,
    });
    render(
      <ProjectWorkspace
        client={{
          createInitiative,
          listInitiatives: vi.fn().mockResolvedValue([]),
          listProjects: vi
            .fn()
            .mockResolvedValue([
              { id: 'project-1', name: 'Orbit', status: 'active', updatedAtEpochMillis: 1 },
            ]),
        }}
      />,
    );

    await screen.findByRole('heading', { name: 'Espaço do projeto' });
    await user.type(screen.getByLabelText('Título da iniciativa'), 'Alpha');
    await user.type(screen.getByLabelText('Objetivo da iniciativa'), 'Ship it');
    await user.click(screen.getByRole('button', { name: 'Criar iniciativa' }));

    expect(createInitiative).toHaveBeenCalledWith({
      projectId: 'project-1',
      title: 'Alpha',
      objective: 'Ship it',
    });
    expect(await screen.findByText('Alpha')).toBeInTheDocument();
  });
});
