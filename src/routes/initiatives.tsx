import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { InitiativeWorkspace } from '@/features/initiative/initiative-workspace';
import { ProjectWorkspace } from '@/features/project/project-workspace';

export const Route = createFileRoute('/initiatives')({ component: InitiativesPage });

function InitiativesPage() {
  return (
    <>
      <ProjectWorkspace client={orbitClient} />
      <InitiativeWorkspace client={orbitClient} />
    </>
  );
}
