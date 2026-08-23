import type { Meta, StoryObj } from '@storybook/react-vite';

import { Button } from './button';

const meta = { component: Button, title: 'Shared/Button' } satisfies Meta<typeof Button>;
export default meta;
type Story = StoryObj<typeof meta>;

export const Variants: Story = {
  render: () => (
    <div className="flex gap-2">
      <Button>Principal</Button>
      <Button variant="secondary">Secundário</Button>
      <Button variant="ghost">Discreto</Button>
      <Button variant="danger">Perigoso</Button>
    </div>
  ),
};
