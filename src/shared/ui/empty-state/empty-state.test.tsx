import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { EmptyState } from './empty-state';

describe('EmptyState', () => {
  it('renders the guidance and optional action', () => {
    render(<EmptyState action={<button type="button">Criar</button>}>Sem itens</EmptyState>);
    expect(screen.getByText('Sem itens')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Criar' })).toBeInTheDocument();
  });
});
