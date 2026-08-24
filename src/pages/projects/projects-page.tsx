import type { CommandCenterClient } from '@/features/command-center/command-center';
import { CommandCenter } from '@/features/command-center/command-center';

export function ProjectsPage({ client }: { client: CommandCenterClient }) {
  return <CommandCenter client={client} />;
}
