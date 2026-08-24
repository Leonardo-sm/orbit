import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import type {
  CodeRepository,
  CodeWork,
  CodeWorktree,
  ProjectWorktreePreview,
  RepositoryImportPreview,
} from '@/app/orbit-client';

import type { CodeChatClient } from '../code-chat-workspace';

export const codeProjectKeys = {
  all: ['code', 'projects'] as const,
  worktrees: (projectId: string) => ['code', 'projects', projectId, 'worktrees'] as const,
  work: ['code', 'work'] as const,
};

export function useCodeRepositories(client: Pick<CodeChatClient, 'listCodeRepositories'>) {
  return useQuery({
    queryKey: codeProjectKeys.all,
    queryFn: () => client.listCodeRepositories(),
    networkMode: 'always',
    retry: false,
    refetchOnReconnect: false,
    refetchOnWindowFocus: false,
  });
}

export function usePreviewRepositoryImport(
  client: Pick<CodeChatClient, 'previewRepositoryImport'>,
) {
  return useMutation({ mutationFn: () => client.previewRepositoryImport(), networkMode: 'always' });
}

export function useConfirmRepositoryImport(
  client: Pick<CodeChatClient, 'confirmRepositoryImport'>,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (previewId: string) => client.confirmRepositoryImport({ previewId }),
    networkMode: 'always',
    onSuccess: (project) => {
      queryClient.setQueryData<CodeRepository[]>(codeProjectKeys.all, (current = []) => [
        project,
        ...current.filter((item) => item.id !== project.id),
      ]);
    },
  });
}

export function useOpenRepositoryConversation(
  client: Pick<CodeChatClient, 'openRepositoryConversation'>,
) {
  return useMutation({
    mutationFn: (input: { repositoryId: string; modelId: string }) =>
      client.openRepositoryConversation(input),
    networkMode: 'always',
  });
}

export type PendingRepositoryImport = RepositoryImportPreview;

export function useProjectWorktrees(
  client: { listProjectWorktrees(projectId: string): Promise<CodeWorktree[]> },
  projectId: string | undefined,
) {
  return useQuery({
    queryKey: codeProjectKeys.worktrees(projectId ?? 'none'),
    queryFn: () => client.listProjectWorktrees(projectId!),
    enabled: Boolean(projectId),
    networkMode: 'always',
    retry: false,
    refetchOnReconnect: false,
    refetchOnWindowFocus: false,
  });
}

export function usePreviewProjectWorktree(client: {
  previewProjectWorktree(input: {
    projectId: string;
    title: string;
    branch: string;
  }): Promise<ProjectWorktreePreview>;
}) {
  return useMutation({
    mutationFn: (input: { projectId: string; title: string; branch: string }) =>
      client.previewProjectWorktree(input),
    networkMode: 'always',
  });
}

export function useConfirmProjectWorktree(client: {
  confirmProjectWorktree(input: { previewId: string }): Promise<CodeWorktree>;
}) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (preview: ProjectWorktreePreview) =>
      client.confirmProjectWorktree({ previewId: preview.id }),
    networkMode: 'always',
    onSuccess: (worktree) => {
      queryClient.setQueryData<CodeWorktree[]>(
        codeProjectKeys.worktrees(worktree.projectId),
        (current = []) => [worktree, ...current.filter((item) => item.id !== worktree.id)],
      );
    },
  });
}

export function useOpenWorktreeConversation(client: {
  openWorktreeConversation(input: {
    environmentId: string;
    modelId: string;
  }): ReturnType<NonNullable<CodeChatClient['openWorktreeConversation']>>;
}) {
  return useMutation({
    mutationFn: (input: { environmentId: string; modelId: string }) =>
      client.openWorktreeConversation(input),
    networkMode: 'always',
  });
}

export function useCodeWork(client: { listCodeWork(): Promise<CodeWork[]> }) {
  return useQuery({
    queryKey: codeProjectKeys.work,
    queryFn: () => client.listCodeWork(),
    networkMode: 'always',
    retry: false,
    refetchOnReconnect: false,
    refetchOnWindowFocus: false,
  });
}

export function useCreateCodeWork(client: {
  createCodeWork(input: {
    title: string;
    objective: string;
    workType: CodeWork['workType'];
    projectIds: string[];
  }): Promise<CodeWork>;
}) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: {
      title: string;
      objective: string;
      workType: CodeWork['workType'];
      projectIds: string[];
    }) => client.createCodeWork(input),
    networkMode: 'always',
    onSuccess: (work) => {
      queryClient.setQueryData<CodeWork[]>(codeProjectKeys.work, (current = []) => [
        work,
        ...current.filter((item) => item.id !== work.id),
      ]);
    },
  });
}
