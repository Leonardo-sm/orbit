import type { Meta, StoryObj } from '@storybook/react-vite';

import { FreeChatWorkspace } from './free-chat';

const meta = {
  component: FreeChatWorkspace,
  title: 'Features/FreeChat/Workspace',
} satisfies Meta<typeof FreeChatWorkspace>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Empty: Story = {
  args: {
    client: {
      createFreeConversation: () =>
        Promise.resolve({
          id: 'chat-1',
          scope: 'free',
          title: 'Novo chat',
          createdAtEpochMillis: 0,
          updatedAtEpochMillis: 0,
        }),
      interruptFreeChat: () => Promise.resolve('interrupt_requested' as const),
      listFreeConversationMessages: () => Promise.resolve([]),
      listFreeConversations: () => Promise.resolve([]),
      sendFreeChatMessage: () =>
        Promise.resolve({
          status: 'completed' as const,
          userMessage: {
            id: 'message-1',
            conversationId: 'chat-1',
            author: 'user' as const,
            content: 'Olá',
            sequence: 1,
            createdAtEpochMillis: 0,
          },
        }),
    },
  },
};
