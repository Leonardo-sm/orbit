import type { FreeChatClient } from '@/features/free-chat/free-chat';
import { FreeChatWorkspace } from '@/features/free-chat/free-chat';

export function HomePage({ client }: { client: FreeChatClient }) {
  return <FreeChatWorkspace client={client} />;
}
