import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { Select } from './select';

describe('Select', () => {
  it('selects an accessible option', async () => {
    const user = userEvent.setup();
    const onValueChange = vi.fn();
    render(
      <Select
        aria-label="Projeto"
        onValueChange={onValueChange}
        options={[
          { label: 'Orbit', value: 'orbit' },
          { label: 'Outro projeto', value: 'other' },
        ]}
        value="other"
      />,
    );

    await user.click(screen.getByRole('combobox', { name: 'Projeto' }));
    await user.click(screen.getByRole('option', { name: 'Orbit' }));
    expect(onValueChange).toHaveBeenCalledWith('orbit');
  });

  it('can be disabled while a related operation is pending', () => {
    render(
      <Select
        aria-label="Modelo"
        disabled
        onValueChange={() => undefined}
        options={[{ label: 'Sol', value: 'sol' }]}
        value="sol"
      />,
    );

    expect(screen.getByRole('combobox', { name: 'Modelo' })).toBeDisabled();
  });
});
