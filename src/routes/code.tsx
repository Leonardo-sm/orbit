import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { CodePage } from '@/pages/code/code-page';

export const Route = createFileRoute('/code')({ component: CodeRoutePage });

function CodeRoutePage() {
  return <CodePage client={orbitClient} />;
}
