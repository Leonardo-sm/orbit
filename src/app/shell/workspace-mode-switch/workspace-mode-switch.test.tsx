import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { WorkspaceModeSwitch } from './workspace-mode-switch';

describe('WorkspaceModeSwitch', () => {
  it('exposes both destinations and requests a mode change', async () => {
    const user = userEvent.setup();
    const onModeChange = vi.fn();
    render(
      <WorkspaceModeSwitch
        ariaLabel="Modo do workspace"
        chatLabel="Chat"
        codeLabel="Code"
        mode="chat"
        onModeChange={onModeChange}
      />,
    );

    expect(screen.getByRole('button', { name: 'Chat' })).toHaveAttribute('aria-pressed', 'true');
    await user.click(screen.getByRole('button', { name: 'Code' }));
    expect(onModeChange).toHaveBeenCalledWith('code');
  });
});
