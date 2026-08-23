import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { InlineAlert } from './inline-alert';

describe('InlineAlert', () => {
  it('uses an alert role for errors and a status role for progress', () => {
    const { rerender } = render(<InlineAlert>Falhou</InlineAlert>);
    expect(screen.getByRole('alert')).toHaveTextContent('Falhou');
    rerender(<InlineAlert variant="status">Pronto</InlineAlert>);
    expect(screen.getByRole('status')).toHaveTextContent('Pronto');
  });
});
