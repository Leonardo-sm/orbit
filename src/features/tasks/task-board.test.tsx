import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { TaskBoard } from './task-board';

describe('TaskBoard', () => {
  it('creates a task through the client', async () => {
    const user = userEvent.setup();
    const createTask = vi.fn().mockResolvedValue({
      id: 'task-1',
      initiativeId: 'initiative-1',
      title: 'Testar',
      status: 'todo',
      priority: 'normal',
      updatedAtEpochMillis: 1,
    });
    render(
      <TaskBoard
        client={{ createTask, listTasks: vi.fn().mockResolvedValue([]), transitionTask: vi.fn() }}
        initiativeId="initiative-1"
      />,
    );

    await user.type(screen.getByLabelText('Título da tarefa'), 'Testar');
    await user.click(screen.getByRole('button', { name: 'Adicionar' }));

    expect(createTask).toHaveBeenCalledWith({
      initiativeId: 'initiative-1',
      title: 'Testar',
      priority: 'normal',
    });
    expect(await screen.findByText('Testar')).toBeInTheDocument();
  });
});
