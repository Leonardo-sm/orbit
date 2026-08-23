import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { CommandCenter } from '@/features/command-center/command-center';

export const Route = createFileRoute('/projects')({ component: ProjectsPage });

function ProjectsPage() {
  return <CommandCenter client={orbitClient} />;
}
