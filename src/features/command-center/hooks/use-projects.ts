import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import type { Project } from '@/app/orbit-client';

import type { CommandCenterClient } from '../command-center';

const projectsKey = ['projects'] as const;

export function useProjects(client: Pick<CommandCenterClient, 'listProjects'>) {
  return useQuery({ queryKey: projectsKey, queryFn: () => client.listProjects() });
}

export function useCreateProject(client: Pick<CommandCenterClient, 'createProject'>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: { name: string }) => client.createProject(input),
    onSuccess: (project) => {
      queryClient.setQueryData<Project[]>(projectsKey, (current = []) => [project, ...current]);
    },
  });
}
