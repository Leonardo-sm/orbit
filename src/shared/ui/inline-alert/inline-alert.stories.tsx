import type { Meta, StoryObj } from '@storybook/react-vite';

import { InlineAlert } from './inline-alert';

const meta = { component: InlineAlert, title: 'Shared/InlineAlert' } satisfies Meta<
  typeof InlineAlert
>;
export default meta;
type Story = StoryObj<typeof meta>;

export const Error: Story = { args: { children: 'Não foi possível concluir a ação.' } };
export const Status: Story = { args: { children: 'Ação concluída.', variant: 'status' } };
