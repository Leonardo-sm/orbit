import { Link, useNavigate, useRouterState } from '@tanstack/react-router';
import { Moon, Settings, Sparkles, Sun } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { cn } from '@/shared/lib/cn';

import { WorkspaceModeSwitch } from './workspace-mode-switch/workspace-mode-switch';
import type { WorkspaceMode } from './workspace-mode-switch/workspace-mode-switch';
import { WorkspaceSidebarHostContext } from './workspace-sidebar-context';
import { WindowTitlebar } from './window-titlebar/window-titlebar';

import { navItem, navItemActive, navItemInactive, shellFrame, sidebar } from './app-shell.styles';

type NavigationItem = {
  activePaths?: readonly string[];
  description: string;
  icon: typeof Sparkles;
  label: string;
  to: '/';
};

const navigationItems: readonly NavigationItem[] = [
  {
    activePaths: ['/', '/code'],
    label: 'Workspace',
    icon: Sparkles,
    description: 'Chat e sessões de código',
    to: '/',
  },
];

const pageTitles: Record<string, string> = {
  '/initiatives': 'Iniciativas',
  '/jira': 'Jira',
  '/projects': 'Projetos',
  '/settings': 'Configurações',
};

export function AppShell({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  const [theme, setTheme] = useState<'dark' | 'light'>('dark');
  const [sidebarHost, setSidebarHost] = useState<HTMLElement | null>(null);
  const isWorkspace = pathname === '/' || pathname === '/code';
  const workspaceMode: WorkspaceMode = pathname === '/code' ? 'code' : 'chat';
  const title = isWorkspace
    ? t(workspaceMode === 'chat' ? 'workspace.chat' : 'workspace.code')
    : (pageTitles[pathname] ?? 'Orbit');
  const workspaceSubtitle = t(
    workspaceMode === 'chat' ? 'workspace.chatDescription' : 'workspace.codeDescription',
  );

  useEffect(() => {
    document.documentElement.dataset['theme'] = theme;
  }, [theme]);

  const modeSwitch = isWorkspace ? (
    <WorkspaceModeSwitch
      ariaLabel={t('workspace.modeLabel')}
      chatLabel={t('workspace.chat')}
      codeLabel={t('workspace.code')}
      mode={workspaceMode}
      onModeChange={(mode) => void navigate({ to: mode === 'chat' ? '/' : '/code' })}
    />
  ) : undefined;

  return (
    <WorkspaceSidebarHostContext.Provider value={sidebarHost}>
      <div className="flex h-dvh w-full flex-col overflow-hidden bg-orbit-surface text-orbit-text">
        <WindowTitlebar
          centerContent={modeSwitch}
          labels={{
            close: t('windowControls.close'),
            controls: t('windowControls.controls'),
            maximize: t('windowControls.maximize'),
            minimize: t('windowControls.minimize'),
            productName: t('windowControls.productName'),
            titlebar: t('windowControls.titlebar'),
          }}
        />

        <main className="min-h-0 flex-1 overflow-hidden">
          <div className={shellFrame}>
            <aside className={sidebar}>
              <nav aria-label="Navegação principal" className="space-y-1">
                {navigationItems.map((item) => {
                  const Icon = item.icon;
                  const isActive = item.activePaths?.includes(pathname) ?? pathname === item.to;
                  return (
                    <Link
                      aria-current={isActive ? 'page' : undefined}
                      className={cn(navItem, isActive ? navItemActive : navItemInactive)}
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

              <div
                className="orbit-context-sidebar mt-4 min-h-0 flex-1 overflow-hidden border-t border-orbit-sidebar-border pt-4"
                ref={setSidebarHost}
              />

              <div className="border-t border-orbit-sidebar-border pt-4">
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

            <section className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-orbit-workspace">
              <header className="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-orbit-workspace-border px-3 sm:px-6">
                <div className="flex min-w-0 items-center gap-3">
                  {isWorkspace ? (
                    <span className="text-xs font-semibold uppercase tracking-[0.12em] text-orbit-workspace-muted">
                      {title}
                    </span>
                  ) : (
                    <h1 className="text-xs font-semibold uppercase tracking-[0.12em] text-orbit-workspace-muted">
                      {title}
                    </h1>
                  )}
                  {isWorkspace ? (
                    <span className="hidden h-3 w-px bg-orbit-workspace-border sm:block" />
                  ) : null}
                  {isWorkspace ? (
                    <span className="hidden truncate text-xs text-orbit-workspace-muted xl:inline">
                      {workspaceSubtitle}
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
                  isWorkspace
                    ? 'overflow-hidden'
                    : 'mx-auto max-w-5xl overflow-y-auto px-5 py-10 sm:px-8 sm:py-14',
                )}
              >
                {children}
              </div>
            </section>
          </div>
        </main>
      </div>
    </WorkspaceSidebarHostContext.Provider>
  );
}
