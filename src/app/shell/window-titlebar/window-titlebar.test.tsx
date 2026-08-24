import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import {
  closeCurrentWindow,
  minimizeCurrentWindow,
  toggleCurrentWindowMaximize,
} from './window-titlebar-client';
import { WindowTitlebar } from './window-titlebar';

vi.mock('./window-titlebar-client', () => ({
  closeCurrentWindow: vi.fn().mockResolvedValue(undefined),
  minimizeCurrentWindow: vi.fn().mockResolvedValue(undefined),
  startCurrentWindowDragging: vi.fn().mockResolvedValue(undefined),
  toggleCurrentWindowMaximize: vi.fn().mockResolvedValue(undefined),
}));

const labels = {
  close: 'Fechar',
  controls: 'Controles da janela',
  maximize: 'Maximizar',
  minimize: 'Minimizar',
  productName: 'Orbit',
  titlebar: 'Barra de titulo do Orbit',
};

describe('WindowTitlebar', () => {
  it('uses Windows control order and executes each action', async () => {
    const user = userEvent.setup();
    render(<WindowTitlebar labels={labels} platform="windows" />);
    const controls = screen.getByRole('group', { name: labels.controls });
    expect(controls.parentElement).toHaveClass('col-start-3');
    expect(
      within(controls)
        .getAllByRole('button')
        .map((button) => button.ariaLabel),
    ).toEqual([labels.minimize, labels.maximize, labels.close]);
    await user.click(screen.getByRole('button', { name: labels.minimize }));
    await user.click(screen.getByRole('button', { name: labels.maximize }));
    await user.click(screen.getByRole('button', { name: labels.close }));
    expect(minimizeCurrentWindow).toHaveBeenCalledOnce();
    expect(toggleCurrentWindowMaximize).toHaveBeenCalledOnce();
    expect(closeCurrentWindow).toHaveBeenCalledOnce();
  });

  it('uses macOS traffic-light order', () => {
    render(<WindowTitlebar labels={labels} platform="macos" />);
    const controls = screen.getByRole('group', { name: labels.controls });
    expect(
      within(controls)
        .getAllByRole('button')
        .map((button) => button.ariaLabel),
    ).toEqual([labels.close, labels.minimize, labels.maximize]);
  });
});
