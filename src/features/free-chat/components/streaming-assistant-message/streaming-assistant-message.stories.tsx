import type { Meta, StoryObj } from '@storybook/react-vite';
import { I18nextProvider } from 'react-i18next';

import i18n from '@/app/i18n/i18n';

import { StreamingAssistantMessage } from './streaming-assistant-message';

const meta = {
  component: StreamingAssistantMessage,
  decorators: [
    (Story) => (
      <I18nextProvider i18n={i18n}>
        <ol className="max-w-3xl bg-orbit-workspace-raised p-8">
          <Story />
        </ol>
      </I18nextProvider>
    ),
  ],
  title: 'Features/FreeChat/StreamingAssistantMessage',
} satisfies Meta<typeof StreamingAssistantMessage>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Loading: Story = {
  args: { stream: { answer: '', phase: 'starting', reasoning: '' } },
};

export const Reasoning: Story = {
  args: {
    stream: {
      answer: '',
      phase: 'reasoning',
      reasoning: 'Organizando os pontos principais antes de responder.',
    },
  },
};

export const Answering: Story = {
  args: {
    stream: {
      answer: 'A resposta aparece progressivamente enquanto o turno continua.',
      phase: 'answering',
      reasoning: 'O contexto foi analisado e a resposta está pronta.',
    },
  },
};
