import { useContext } from 'react';
import type { ReactNode } from 'react';
import { createPortal } from 'react-dom';

import { WorkspaceSidebarHostContext } from './workspace-sidebar-context';

export function WorkspaceSidebarPortal({ children }: { children: ReactNode }) {
  const host = useContext(WorkspaceSidebarHostContext);
  if (host === undefined) return children;
  return host ? createPortal(children, host) : null;
}
