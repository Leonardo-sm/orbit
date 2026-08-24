import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { MarkdownMessage } from './markdown-message';

describe('MarkdownMessage', () => {
  it('renders CommonMark and GitHub-flavored Markdown', () => {
    render(
      <MarkdownMessage
        content={'## Resultado\n\n- **feito**\n\n| Item | Estado |\n| --- | --- |\n| Chat | ok |'}
      />,
    );

    expect(screen.getByRole('heading', { name: 'Resultado' })).toBeInTheDocument();
    expect(screen.getByText('feito').tagName).toBe('STRONG');
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('does not render raw HTML from an assistant response', () => {
    const { container } = render(
      <MarkdownMessage content={'Texto <script>alert("x")</script> seguro'} />,
    );

    expect(container.querySelector('script')).not.toBeInTheDocument();
    expect(screen.getByText(/Texto/)).toBeInTheDocument();
  });
});
