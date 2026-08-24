import type { Meta, StoryObj } from '@storybook/react-vite';

import { MarkdownMessage } from './markdown-message';

const meta = {
  component: MarkdownMessage,
  title: 'Features/FreeChat/MarkdownMessage',
} satisfies Meta<typeof MarkdownMessage>;

export default meta;
type Story = StoryObj<typeof meta>;

export const RichResponse: Story = {
  args: {
    content:
      '## Plano\n\n1. Persistir o modelo.\n2. Renderizar **Markdown**.\n\n```ts\nconst ready = true;\n```\n\n| Etapa | Estado |\n| --- | --- |\n| Chat | Pronto |',
  },
};
