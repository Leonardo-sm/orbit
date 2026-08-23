import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { describe, expect, it, vi } from 'vitest';

import { CommandCenter } from './command-center';

describe('CommandCenter', () => {
  it('creates a project through the injected Orbit client', async () => {
    const user = userEvent.setup();
    const createProject = vi.fn().mockResolvedValue({
      id: 'project-1',
      name: 'Orbit',
      status: 'active',
      updatedAtEpochMillis: 1,
    });
    render(
      <QueryClientProvider
        client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
      >
        <CommandCenter client={{ createProject, listProjects: vi.fn().mockResolvedValue([]) }} />
      </QueryClientProvider>,
    );

    await screen.findByRole('heading', { name: 'Projetos locais' });
    await user.type(screen.getByLabelText('Nome do projeto'), 'Orbit');
    await user.click(screen.getByRole('button', { name: 'Criar projeto' }));

    expect(createProject).toHaveBeenCalledWith({ name: 'Orbit' });
    expect(await screen.findByText('Orbit')).toBeInTheDocument();
  });
});
