import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { Textarea } from './textarea';

describe('Textarea', () => {
  it('exposes a labeled multiline control', () => {
    render(<Textarea aria-label="Descrição" />);
    expect(screen.getByRole('textbox', { name: 'Descrição' })).toBeInTheDocument();
  });
});
