import type { Meta, StoryObj } from '@storybook/react-vite';

import { CodeEnvironmentWorkspace } from './code-environment';

const meta = {
  title: 'Features/Code Environment',
  component: CodeEnvironmentWorkspace,
  parameters: { layout: 'padded' },
} satisfies Meta<typeof CodeEnvironmentWorkspace>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Ready: Story = {
  args: {
    client: {
      connectCodeRepository: () => Promise.reject(new Error('not needed')),
      confirmWorktreePreview: () => Promise.resolve(undefined),
      getCodeEnvironment: () => Promise.resolve(undefined),
      getCodeRepository: () =>
        Promise.resolve({
          id: 'repository-1',
          projectId: 'project-1',
          name: 'orbit',
          branch: 'main',
          state: 'clean',
        }),
      listInitiatives: () =>
        Promise.resolve([
          {
            id: 'initiative-1',
            projectId: 'project-1',
            title: 'Worktree segura',
            objective: 'Isolar código',
            status: 'planned',
            updatedAtEpochMillis: 1,
          },
        ]),
      listProjects: () =>
        Promise.resolve([
          { id: 'project-1', name: 'Orbit', status: 'active', updatedAtEpochMillis: 1 },
        ]),
      previewWorktreeCreation: () => Promise.reject(new Error('not needed')),
      previewWorktreeRemoval: () => Promise.reject(new Error('not needed')),
      runCodexAnalysis: () => Promise.reject(new Error('not needed')),
      cancelCodexSession: () => Promise.reject(new Error('not needed')),
      getCodexSession: () => Promise.resolve(undefined),
      startCodexSession: () => Promise.reject(new Error('not needed')),
    },
  },
};
