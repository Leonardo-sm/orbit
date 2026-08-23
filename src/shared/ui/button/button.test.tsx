import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { Button } from './button';

describe('Button', () => {
  it('uses a safe button type by default', () => {
    render(<Button>Ação</Button>);

    expect(screen.getByRole('button', { name: 'Ação' })).toHaveAttribute('type', 'button');
  });
});
