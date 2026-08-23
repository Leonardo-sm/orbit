import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { Initiative } from '@/app/orbit-client';
import type { ProjectWorkspaceClient } from '../project-workspace';

export const projectKeys = {
  all: ['projects'] as const,
  initiatives: (id: string) => ['projects', id, 'initiatives'] as const,
};
export function useProjectList(client: Pick<ProjectWorkspaceClient, 'listProjects'>) {
  return useQuery({ queryKey: projectKeys.all, queryFn: () => client.listProjects() });
}
export function useInitiativeList(
  client: Pick<ProjectWorkspaceClient, 'listInitiatives'>,
  projectId?: string,
) {
  return useQuery({
    queryKey: projectKeys.initiatives(projectId ?? 'none'),
    queryFn: () => client.listInitiatives(projectId!),
    enabled: Boolean(projectId),
  });
}
export function useCreateInitiative(
  client: Pick<ProjectWorkspaceClient, 'createInitiative'>,
  projectId?: string,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (
      input: Omit<Parameters<ProjectWorkspaceClient['createInitiative']>[0], 'projectId'>,
    ) => client.createInitiative({ ...input, projectId: projectId! }),
    onSuccess: (initiative) =>
      queryClient.setQueryData<Initiative[]>(projectKeys.initiatives(projectId!), (items = []) => [
        initiative,
        ...items,
      ]),
  });
}
