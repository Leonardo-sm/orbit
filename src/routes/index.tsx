import { createFileRoute } from '@tanstack/react-router';

import { orbitClient } from '@/app/orbit-client';
import { HomePage } from '@/pages/home/home-page';

export const Route = createFileRoute('/')({ component: IndexPage });

function IndexPage() {
  return <HomePage client={orbitClient} />;
}
