import type { Meta, StoryObj } from '@storybook/react-vite';
import { useState } from 'react';

import { Select } from './select';

const meta = { component: Select, title: 'Shared/Select' } satisfies Meta<typeof Select>;
export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {
  args: {
    'aria-label': 'Projeto',
    onValueChange: () => undefined,
    options: [{ label: 'Orbit', value: 'orbit' }],
    value: 'orbit',
  },
  render: () => <SelectStory />,
};

function SelectStory() {
  const [value, setValue] = useState('orbit');
  return (
    <Select
      aria-label="Projeto"
      onValueChange={setValue}
      options={[
        { label: 'Orbit', value: 'orbit' },
        { label: 'Outro projeto', value: 'other' },
      ]}
      value={value}
    />
  );
}
