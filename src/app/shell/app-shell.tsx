import { Link, useRouterState } from '@tanstack/react-router';
import {
  Code2,
  FolderKanban,
  Home,
  Moon,
  Orbit,
  Plus,
  Settings,
  Sun,
  Target,
  Unplug,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';

import { cn } from '@/shared/lib/cn';

import {
  brandMark,
  navItem,
  navItemActive,
  navItemInactive,
  shellFrame,
  sidebar,
} from './app-shell.styles';

type NavigationItem = {
  description: string;
  icon: typeof Home;
  label: string;
  to: '/' | '/code' | '/initiatives' | '/jira' | '/projects';
};

const navigationItems: readonly NavigationItem[] = [
  { label: 'Início', icon: Home, description: 'Conversa e visão geral', to: '/' },
  {
    label: 'Projetos',
    icon: FolderKanban,
    description: 'Projetos e repositórios',
    to: '/projects',
  },
  { label: 'Iniciativas', icon: Target, description: 'Planos e frentes', to: '/initiatives' },
  { label: 'Código', icon: Code2, description: 'Ambientes e sessões', to: '/code' },
  { label: 'Jira', icon: Unplug, description: 'Issues e sincronização', to: '/jira' },
];

const pageTitles: Record<string, string> = {
  '/': 'Início',
  '/code': 'Código',
  '/initiatives': 'Iniciativas',
  '/jira': 'Jira',
  '/projects': 'Projetos',
  '/settings': 'Configurações',
};

export function AppShell({ children }: { children: ReactNode }) {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const [theme, setTheme] = useState<'dark' | 'light'>('dark');
  const title = pageTitles[pathname] ?? 'Orbit';
  const isHome = pathname === '/';

  useEffect(() => {
    document.documentElement.dataset['theme'] = theme;
  }, [theme]);

  return (
    <main className="min-h-dvh bg-orbit-canvas p-2 text-orbit-text sm:p-3">
      <div className={shellFrame}>
        <aside className={sidebar}>
          <div className="flex items-center justify-center gap-2 px-2 md:justify-start">
            <span className={brandMark}>
              <Orbit aria-hidden="true" className="size-4" />
            </span>
            <span className="hidden font-display text-lg font-semibold tracking-[-0.035em] md:inline">
              Orbit
            </span>
          </div>

          <Link
            className="mt-6 flex w-full items-center justify-center gap-3 rounded-orbit-md bg-orbit-sidebar-raised px-3 py-2.5 text-left text-sm font-medium transition hover:bg-orbit-sidebar-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus md:justify-start"
            title="Planejar nova iniciativa"
            to="/initiatives"
          >
            <Plus aria-hidden="true" className="size-4 shrink-0" />
            <span className="hidden md:inline">Nova iniciativa</span>
          </Link>

          <nav aria-label="Navegação principal" className="mt-6 space-y-1">
            {navigationItems.map((item) => {
              const Icon = item.icon;
              return (
                <Link
                  activeOptions={{ exact: item.to === '/' }}
                  activeProps={{ className: cn(navItem, navItemActive) }}
                  className={cn(navItem, navItemInactive)}
                  key={item.to}
                  title={item.description}
                  to={item.to}
                >
                  <Icon aria-hidden="true" className="size-4 shrink-0" />
                  <span className="hidden md:inline">{item.label}</span>
                </Link>
              );
            })}
          </nav>

          <div className="mt-auto border-t border-orbit-sidebar-border pt-4">
            <Link className={cn(navItem, navItemInactive)} title="Configurações" to="/settings">
              <Settings aria-hidden="true" className="size-4 shrink-0" />
              <span className="hidden md:inline">Configurações</span>
            </Link>
            <div className="mt-3 hidden items-center gap-2 px-3 py-2 text-xs text-orbit-sidebar-muted md:flex">
              <span className="size-2 rounded-full bg-orbit-success" />
              Core local disponível
            </div>
          </div>
        </aside>

        <section className="flex min-w-0 flex-1 flex-col bg-orbit-workspace">
          <header className="flex h-14 shrink-0 items-center justify-between border-b border-orbit-workspace-border px-4 sm:px-6">
            <div className="flex items-center gap-3">
              {isHome ? (
                <span className="text-xs font-semibold uppercase tracking-[0.12em] text-orbit-workspace-muted">
                  {title}
                </span>
              ) : (
                <h1 className="text-xs font-semibold uppercase tracking-[0.12em] text-orbit-workspace-muted">
                  {title}
                </h1>
              )}
              {isHome ? (
                <span className="hidden h-3 w-px bg-orbit-workspace-border sm:block" />
              ) : null}
              {isHome ? (
                <span className="hidden text-xs text-orbit-workspace-muted sm:inline">
                  Pense, organize, execute
                </span>
              ) : null}
            </div>
            <div className="flex items-center gap-2">
              <button
                aria-label={theme === 'dark' ? 'Usar tema claro' : 'Usar tema escuro'}
                className="grid size-8 place-items-center rounded-full text-orbit-workspace-muted transition hover:bg-orbit-workspace-raised hover:text-orbit-workspace-text focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus"
                onClick={() => setTheme((current) => (current === 'dark' ? 'light' : 'dark'))}
                type="button"
              >
                {theme === 'dark' ? (
                  <Sun aria-hidden="true" className="size-4" />
                ) : (
                  <Moon aria-hidden="true" className="size-4" />
                )}
              </button>
              <span
                aria-label="Perfil local"
                className="grid size-8 place-items-center rounded-full border border-orbit-workspace-border bg-orbit-workspace-raised text-[0.65rem] font-semibold text-orbit-workspace-text"
                title="Perfil local; edição será disponibilizada posteriormente."
              >
                LM
              </span>
            </div>
          </header>
          <div
            className={cn(
              'flex min-h-0 w-full flex-1 flex-col',
              isHome ? 'p-2 sm:p-3' : 'mx-auto max-w-5xl px-5 py-10 sm:px-8 sm:py-14',
            )}
          >
            {children}
          </div>
        </section>
      </div>
    </main>
  );
}
