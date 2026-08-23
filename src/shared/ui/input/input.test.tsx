import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { Input } from './input';

describe('Input', () => {
  it('forwards native input props', () => {
    render(<Input aria-label="Nome" placeholder="Projeto" />);
    expect(screen.getByRole('textbox', { name: 'Nome' })).toHaveAttribute('placeholder', 'Projeto');
  });
});
