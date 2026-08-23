import { createFileRoute } from '@tanstack/react-router';

export const Route = createFileRoute('/settings')({ component: SettingsPage });

function SettingsPage() {
  return (
    <p className="text-sm text-orbit-workspace-muted">
      As configurações de runtime e integrações serão disponibilizadas após o chat livre.
    </p>
  );
}
