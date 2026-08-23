import type { Meta, StoryObj } from '@storybook/react-vite';

import { Input } from './input';

const meta = { component: Input, title: 'Shared/Input' } satisfies Meta<typeof Input>;
export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = { args: { 'aria-label': 'Nome', placeholder: 'Nome do projeto' } };
