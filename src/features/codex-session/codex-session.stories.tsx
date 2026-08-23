import type { Meta, StoryObj } from '@storybook/react-vite';

import { CodexSessionPanel } from './codex-session';

const meta = {
  title: 'Features/Codex Session',
  component: CodexSessionPanel,
  parameters: { layout: 'padded' },
} satisfies Meta<typeof CodexSessionPanel>;
export default meta;
type Story = StoryObj<typeof meta>;

export const ReadyToStart: Story = {
  args: {
    initiativeId: 'initiative-1',
    client: {
      getCodexSession: () => Promise.resolve(undefined),
      startCodexSession: () => Promise.reject(new Error('not needed')),
      cancelCodexSession: () => Promise.reject(new Error('not needed')),
    },
  },
};
