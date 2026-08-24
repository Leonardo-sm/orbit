import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { ProjectsPage } from '@/pages/projects/projects-page';

export const Route = createFileRoute('/projects')({ component: ProjectsRoutePage });

function ProjectsRoutePage() {
  return <ProjectsPage client={orbitClient} />;
}
