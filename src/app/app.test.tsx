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
    expect(screen.getByRole('banner', { name: 'Barra de título do Orbit' })).toBeInTheDocument();
    expect(screen.getByRole('group', { name: 'Controles da janela' })).toBeInTheDocument();
    expect(screen.queryByRole('link', { name: 'Nova iniciativa' })).not.toBeInTheDocument();
    expect(screen.queryByRole('link', { name: 'Projetos' })).not.toBeInTheDocument();
    expect(screen.queryByRole('link', { name: 'Iniciativas' })).not.toBeInTheDocument();
    expect(screen.queryByRole('link', { name: 'Jira' })).not.toBeInTheDocument();
    expect(screen.getByRole('navigation', { name: 'Conversas recentes' })).toBeInTheDocument();
    expect(document.querySelectorAll('aside')).toHaveLength(1);

    expect(screen.getByRole('link', { name: 'Workspace' })).toHaveAttribute('aria-current', 'page');
    await user.click(screen.getByRole('button', { name: 'Code' }));
    expect(
      await screen.findByRole('heading', { name: 'Converse com o código no contexto certo' }),
    ).toBeInTheDocument();
    expect(screen.getByRole('navigation', { name: 'Projects e Worktrees' })).toBeInTheDocument();
    expect(document.querySelectorAll('aside')).toHaveLength(1);

    await user.click(screen.getByRole('button', { name: 'Chat' }));
    expect(
      await screen.findByRole('heading', { name: 'O que vamos colocar em órbita?' }),
    ).toBeInTheDocument();

    expect(screen.getByLabelText('Mensagem para o Orbit')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Usar tema claro' })).toBeInTheDocument();

    await user.click(screen.getByRole('link', { name: 'Configurações' }));
    expect(
      await screen.findByText(
        'As configurações de runtime e integrações serão disponibilizadas após o chat livre.',
      ),
    ).toBeInTheDocument();
  });
});
