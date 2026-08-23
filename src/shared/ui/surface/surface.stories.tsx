import type { Meta, StoryObj } from '@storybook/react-vite';

import { Surface } from './surface';

const meta = { component: Surface, title: 'Shared/Surface' } satisfies Meta<typeof Surface>;
export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = { args: { children: 'Conteúdo agrupado', className: 'p-4' } };
