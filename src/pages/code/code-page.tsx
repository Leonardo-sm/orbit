import type { CodeChatClient } from '@/features/code-chat/code-chat-workspace';
import { CodeChatWorkspace } from '@/features/code-chat/code-chat-workspace';

export function CodePage({ client }: { client: CodeChatClient }) {
  return <CodeChatWorkspace client={client} />;
}
