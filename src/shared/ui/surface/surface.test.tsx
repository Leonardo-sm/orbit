import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { Surface } from './surface';

describe('Surface', () => {
  it('renders its content in a reusable surface', () => {
    render(<Surface>Conteúdo</Surface>);
    expect(screen.getByText('Conteúdo')).toBeInTheDocument();
  });
});
