import type { Meta, StoryObj } from '@storybook/react-vite';
import { I18nextProvider } from 'react-i18next';

import i18n from '@/app/i18n/i18n';
import { HomePage } from '@/pages/home/home-page';

const meta = {
  component: HomePage,
  decorators: [
    (Story) => (
      <I18nextProvider i18n={i18n}>
        <Story />
      </I18nextProvider>
    ),
  ],
  title: 'Features/FreeChat/Workspace',
} satisfies Meta<typeof HomePage>;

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
          modelId: 'gpt-5.6-sol',
          createdAtEpochMillis: 0,
          updatedAtEpochMillis: 0,
        }),
      interruptFreeChat: () => Promise.resolve('interrupt_requested' as const),
      deleteFreeConversation: (id) => Promise.resolve({ id }),
      listFreeConversationMessages: () => Promise.resolve([]),
      listFreeConversations: () => Promise.resolve([]),
      previewDeleteFreeConversation: (id) =>
        Promise.resolve({ id, title: 'Novo chat', messageCount: 0 }),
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
      updateFreeConversationModel: (input) =>
        Promise.resolve({
          id: input.id,
          scope: 'free' as const,
          title: 'Novo chat',
          modelId: input.modelId,
          createdAtEpochMillis: 0,
          updatedAtEpochMillis: 0,
        }),
    },
  },
};
