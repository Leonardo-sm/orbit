import { useState } from 'react';

import type { Task } from '../../app/orbit-client';
import { Button } from '../../shared/ui/button/button';
import { InlineAlert } from '../../shared/ui/inline-alert/inline-alert';
import { Input } from '../../shared/ui/input/input';
import { Surface } from '../../shared/ui/surface/surface';
import { useCreateTask, useTasks, useTransitionTask } from './hooks/use-tasks';

export type TaskBoardClient = {
  createTask(input: {
    initiativeId: string;
    title: string;
    priority: Task['priority'];
  }): Promise<Task>;
  listTasks(initiativeId: string): Promise<Task[]>;
  transitionTask(input: { id: string; status: Task['status'] }): Promise<Task>;
};

export function TaskBoard({
  client,
  initiativeId,
}: {
  client: TaskBoardClient;
  initiativeId: string;
}) {
  const [title, setTitle] = useState('');
  const [errorMessage, setErrorMessage] = useState<string>();

  const tasksQuery = useTasks(client, initiativeId);
  const createTaskMutation = useCreateTask(client, initiativeId);
  const transitionTaskMutation = useTransitionTask(client, initiativeId);
  const tasks = tasksQuery.data ?? [];

  async function createTask(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!title.trim()) return;
    try {
      await createTaskMutation.mutateAsync({
        title: title.trim(),
        priority: 'normal',
      });
      setTitle('');
    } catch {
      setErrorMessage('Não foi possível criar a tarefa.');
    }
  }

  async function advance(task: Task) {
    const status = task.status === 'todo' ? 'in_progress' : 'done';
    try {
      await transitionTaskMutation.mutateAsync({ id: task.id, status });
    } catch {
      setErrorMessage('Essa transição de tarefa não foi permitida.');
    }
  }

  return (
    <section aria-labelledby="tasks-title" className="mt-8">
      <h3 id="tasks-title" className="text-sm font-semibold text-orbit-workspace-text">
        Tarefas
      </h3>
      <form className="mt-3 flex gap-2" onSubmit={(event) => void createTask(event)}>
        <label className="sr-only" htmlFor="task-title">
          Título da tarefa
        </label>
        <Input
          className="flex-1"
          id="task-title"
          onChange={(event) => setTitle(event.target.value)}
          placeholder="Próxima tarefa"
          value={title}
        />
        <Button size="sm" type="submit">
          Adicionar
        </Button>
      </form>
      {errorMessage ? <InlineAlert className="mt-2">{errorMessage}</InlineAlert> : null}
      <ul className="mt-4 space-y-2">
        {tasks.map((task) => (
          <li key={task.id}>
            <Surface className="flex items-center justify-between gap-3 p-3">
              <span className="text-sm text-orbit-workspace-text">{task.title}</span>
              {task.status === 'done' ? (
                <span className="text-xs text-orbit-success">Concluída</span>
              ) : (
                <Button onClick={() => void advance(task)} size="sm" variant="ghost">
                  {task.status === 'todo' ? 'Iniciar' : 'Concluir'}
                </Button>
              )}
            </Surface>
          </li>
        ))}
      </ul>
    </section>
  );
}
