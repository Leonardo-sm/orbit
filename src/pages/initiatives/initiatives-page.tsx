import type { InitiativeWorkspaceClient } from '@/features/initiative/initiative-workspace';
import { InitiativeWorkspace } from '@/features/initiative/initiative-workspace';
import type { ProjectWorkspaceClient } from '@/features/project/project-workspace';
import { ProjectWorkspace } from '@/features/project/project-workspace';

type InitiativesPageClient = InitiativeWorkspaceClient & ProjectWorkspaceClient;

export function InitiativesPage({ client }: { client: InitiativesPageClient }) {
  return (
    <>
      <ProjectWorkspace client={client} />
      <InitiativeWorkspace client={client} />
    </>
  );
}
