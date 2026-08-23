import type { Meta, StoryObj } from '@storybook/react-vite';

import { CommandCenter } from './command-center';

const meta = {
  title: 'Features/Command Center',
  component: CommandCenter,
  parameters: { layout: 'padded' },
} satisfies Meta<typeof CommandCenter>;

export default meta;

type Story = StoryObj<typeof meta>;

export const Empty: Story = {
  args: {
    client: {
      createProject: () =>
        Promise.resolve({
          id: 'project-1',
          name: 'Orbit',
          status: 'active',
          updatedAtEpochMillis: 1,
        }),
      listProjects: () => Promise.resolve([]),
    },
  },
};

export const WithProjects: Story = {
  args: {
    client: {
      createProject: () =>
        Promise.resolve({
          id: 'project-3',
          name: 'Novo projeto',
          status: 'active',
          updatedAtEpochMillis: 1,
        }),
      listProjects: () =>
        Promise.resolve([
          { id: 'project-1', name: 'Orbit', status: 'active', updatedAtEpochMillis: 1 },
          {
            id: 'project-2',
            name: 'Aplicativo desktop',
            status: 'active',
            updatedAtEpochMillis: 1,
          },
        ]),
    },
  },
};

export const Unavailable: Story = {
  args: {
    client: {
      createProject: () => Promise.reject(new Error('unavailable')),
      listProjects: () => Promise.reject(new Error('unavailable')),
    },
  },
};
