import type { Meta, StoryObj } from '@storybook/react-vite';
import { useState } from 'react';

import { WorkspaceModeSwitch } from './workspace-mode-switch';
import type { WorkspaceMode } from './workspace-mode-switch';

const meta = {
  component: WorkspaceModeSwitch,
  title: 'App/Shell/WorkspaceModeSwitch',
} satisfies Meta<typeof WorkspaceModeSwitch>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Interactive: Story = {
  args: {
    ariaLabel: 'Modo do workspace',
    chatLabel: 'Chat',
    codeLabel: 'Code',
    mode: 'chat',
    onModeChange: () => undefined,
  },
  render: function InteractiveSwitch() {
    const [mode, setMode] = useState<WorkspaceMode>('chat');
    return (
      <WorkspaceModeSwitch
        ariaLabel="Modo do workspace"
        chatLabel="Chat"
        codeLabel="Code"
        mode={mode}
        onModeChange={setMode}
      />
    );
  },
};
