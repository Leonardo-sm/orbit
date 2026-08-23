import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import type { Task } from '@/app/orbit-client';

import type { TaskBoardClient } from '../task-board';

const tasksKey = (initiativeId: string) => ['tasks', initiativeId] as const;

export function useTasks(client: TaskBoardClient, initiativeId: string) {
  return useQuery({
    queryKey: tasksKey(initiativeId),
    queryFn: () => client.listTasks(initiativeId),
  });
}

export function useCreateTask(client: TaskBoardClient, initiativeId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { title: string; priority: Task['priority'] }) =>
      client.createTask({ initiativeId, ...input }),
    onSuccess: (task) =>
      queryClient.setQueryData<Task[]>(tasksKey(initiativeId), (current = []) => [
        ...current,
        task,
      ]),
  });
}

export function useTransitionTask(client: TaskBoardClient, initiativeId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { id: string; status: Task['status'] }) => client.transitionTask(input),
    onSuccess: (task) =>
      queryClient.setQueryData<Task[]>(tasksKey(initiativeId), (current = []) =>
        current.map((item) => (item.id === task.id ? task : item)),
      ),
  });
}
