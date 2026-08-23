import { createFileRoute } from '@tanstack/react-router';

export const Route = createFileRoute('/jira')({ component: JiraPage });

function JiraPage() {
  return (
    <p className="text-sm text-orbit-workspace-muted">
      A integração Jira entra após a primeira alpha.
    </p>
  );
}
