import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';

import { App } from './app';
import { router } from './router';

describe('App', () => {
  it('renders the shell and transitions between the file-based routes', async () => {
    const user = userEvent.setup();
    render(<App />);
    await router.navigate({ to: '/' });

    expect(
      await screen.findByRole('heading', { name: 'O que vamos colocar em órbita?' }),
    ).toBeInTheDocument();
    expect(screen.getByRole('navigation', { name: 'Navegação principal' })).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Nova iniciativa' })).toBeInTheDocument();

    await user.click(screen.getByRole('link', { name: 'Código' }));
    expect(await screen.findByRole('heading', { name: 'Código' })).toBeInTheDocument();

    await user.click(screen.getByRole('link', { name: 'Início' }));
    expect(
      await screen.findByRole('heading', { name: 'O que vamos colocar em órbita?' }),
    ).toBeInTheDocument();

    expect(screen.getByLabelText('Mensagem para o Orbit')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Usar tema claro' })).toBeInTheDocument();

    await user.click(screen.getByRole('link', { name: 'Jira' }));
    expect(
      await screen.findByText('A integração Jira entra após a primeira alpha.'),
    ).toBeInTheDocument();

    await user.click(screen.getByRole('link', { name: 'Configurações' }));
    expect(
      await screen.findByText(
        'As configurações de runtime e integrações serão disponibilizadas após o chat livre.',
      ),
    ).toBeInTheDocument();
  });
});
