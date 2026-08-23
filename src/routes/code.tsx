import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { CodeEnvironmentWorkspace } from '@/features/code-environment/code-environment';

export const Route = createFileRoute('/code')({ component: CodePage });

function CodePage() {
  return <CodeEnvironmentWorkspace client={orbitClient} />;
}
