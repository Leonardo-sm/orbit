import type { Meta, StoryObj } from '@storybook/react-vite';

import { CodeChatWorkspace } from './code-chat-workspace';

const meta = {
  component: CodeChatWorkspace,
  parameters: { layout: 'fullscreen' },
  title: 'Features/CodeChat/Workspace',
} satisfies Meta<typeof CodeChatWorkspace>;

export default meta;
type Story = StoryObj<typeof meta>;

export const RepositoryReady: Story = {
  args: {
    client: {
      confirmRepositoryImport: () => Promise.reject(new Error('not needed')),
      interruptRepositoryChat: () => Promise.resolve('interrupt_requested'),
      listCodeRepositories: () =>
        Promise.resolve([
          {
            id: 'repository-1',
            name: 'orbit',
            branch: 'main',
            state: 'clean',
          },
        ]),
      listRepositoryConversationMessages: () => Promise.resolve([]),
      openRepositoryConversation: () =>
        Promise.resolve({
          id: 'conversation-1',
          scope: 'repository',
          targetId: 'repository-1',
          title: 'orbit · principal',
          modelId: 'gpt-5.6-sol',
          createdAtEpochMillis: 1,
          updatedAtEpochMillis: 1,
        }),
      previewRepositoryImport: () => Promise.resolve(undefined),
      sendRepositoryChatMessage: () => Promise.reject(new Error('not needed')),
      updateFreeConversationModel: () => Promise.reject(new Error('not needed')),
    },
  },
};
