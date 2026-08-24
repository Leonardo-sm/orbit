import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { InitiativesPage } from '@/pages/initiatives/initiatives-page';

export const Route = createFileRoute('/initiatives')({ component: InitiativesRoutePage });

function InitiativesRoutePage() {
  return <InitiativesPage client={orbitClient} />;
}
