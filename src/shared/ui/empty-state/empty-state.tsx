import type { ReactNode } from 'react';

export function EmptyState({ action, children }: { action?: ReactNode; children: ReactNode }) {
  return (
    <div className="grid min-h-32 place-items-center text-center text-sm text-orbit-workspace-muted">
      <div>
        <p>{children}</p>
        {action ? <div className="mt-3">{action}</div> : null}
      </div>
    </div>
  );
}
