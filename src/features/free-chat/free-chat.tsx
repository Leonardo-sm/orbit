import { useEffect, useRef, useState } from 'react';
import { Atom, Clock3, Lightbulb, MessageSquareText, Orbit, Plus, Sparkles } from 'lucide-react';
import { ChatComposer } from './components/chat-composer/chat-composer';

import type {
  FreeChatTurn,
  FreeConversation,
  FreeConversationMessage,
} from '../../app/orbit-client';
import { cn } from '../../shared/lib/cn';
import {
  assistantMessage,
  chatBody,
  chatHeader,
  chatHeaderCopy,
  chatHeaderTitle,
  chatMode,
  chatWorkspace,
  conversationButton,
  conversationButtonActive,
  conversationButtonIdle,
  conversationList,
  emptyHistory,
  emptyHistoryIcon,
  hero,
  heroDescription,
  heroEyebrow,
  heroOrbitalGlow,
  heroTitle,
  historyHeader,
  historyLabel,
  historyPanel,
  historyTitle,
  messageList,
  newChatButton,
  promptCard,
  promptDescription,
  promptGrid,
  promptIcon,
  promptTitle,
  statusMessage,
  userMessage,
} from './free-chat.styles';

export type FreeChatClient = {
  createFreeConversation(title: string): Promise<FreeConversation>;
  interruptFreeChat(conversationId: string): Promise<'interrupt_requested'>;
  listFreeConversationMessages(conversationId: string): Promise<FreeConversationMessage[]>;
  listFreeConversations(): Promise<FreeConversation[]>;
  sendFreeChatMessage(input: { conversationId: string; content: string }): Promise<FreeChatTurn>;
};

type PromptSuggestion = {
  description: string;
  icon: typeof Lightbulb;
  prompt: string;
  title: string;
};

const promptSuggestions: readonly PromptSuggestion[] = [
  {
    icon: Lightbulb,
    title: 'Explorar uma ideia',
    description: 'Desembarace uma hipótese antes de transformá-la em trabalho.',
    prompt: 'Quero explorar uma ideia: ',
  },
  {
    icon: Orbit,
    title: 'Planejar uma iniciativa',
    description: 'Organize objetivo, decisões e próximos movimentos.',
    prompt: 'Ajude-me a planejar uma iniciativa para ',
  },
  {
    icon: MessageSquareText,
    title: 'Retomar um contexto',
    description: 'Reconstrua o fio de uma decisão ou frente em andamento.',
    prompt: 'Quero retomar este contexto: ',
  },
];

function conversationTitle(content: string) {
  const firstLine = content.trim().split('\n')[0] ?? 'Novo chat';
  return firstLine.length > 48 ? `${firstLine.slice(0, 45)}…` : firstLine;
}

export function FreeChatWorkspace({ client }: { client: FreeChatClient }) {
  const [conversations, setConversations] = useState<FreeConversation[]>([]);
  const [conversationId, setConversationId] = useState<string>();
  const [messages, setMessages] = useState<FreeConversationMessage[]>([]);
  const [draft, setDraft] = useState('');
  const [isSending, setIsSending] = useState(false);
  const [status, setStatus] = useState<string>();
  const composerRef = useRef<HTMLTextAreaElement>(null);
  const messagesEndRef = useRef<HTMLLIElement>(null);

  useEffect(() => {
    void client
      .listFreeConversations()
      .then(setConversations)
      .catch(() => setStatus('Não foi possível carregar os chats locais.'));
  }, [client]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView?.({ behavior: 'smooth', block: 'end' });
  }, [messages]);

  function startConversation() {
    setConversationId(undefined);
    setMessages([]);
    setDraft('');
    setStatus(undefined);
    requestAnimationFrame(() => composerRef.current?.focus());
  }

  async function openConversation(id: string) {
    setConversationId(id);
    setStatus('Abrindo conversa…');
    try {
      setMessages(await client.listFreeConversationMessages(id));
      setStatus(undefined);
    } catch {
      setStatus('Não foi possível abrir o histórico deste chat.');
    }
  }

  async function send(content: string) {
    content = content.trim();
    if (!content || isSending) return;

    setDraft('');
    setIsSending(true);
    setStatus('Orbit está pensando…');

    try {
      let activeConversationId = conversationId;
      if (!activeConversationId) {
        const conversation = await client.createFreeConversation(conversationTitle(content));
        activeConversationId = conversation.id;
        setConversationId(conversation.id);
        setConversations((items) => [conversation, ...items]);
      }

      const pendingMessage: FreeConversationMessage = {
        id: `pending-${crypto.randomUUID()}`,
        conversationId: activeConversationId,
        author: 'user',
        content,
        sequence: messages.length + 1,
        createdAtEpochMillis: Date.now(),
      };
      setMessages((items) => [...items, pendingMessage]);

      const turn = await client.sendFreeChatMessage({
        conversationId: activeConversationId,
        content,
      });
      setMessages((items) => [
        ...items.filter((message) => message.id !== pendingMessage.id),
        turn.userMessage,
        ...(turn.assistantMessage ? [turn.assistantMessage] : []),
      ]);
      setStatus(turn.status === 'interrupted' ? 'Resposta interrompida.' : undefined);
    } catch {
      setDraft(content);
      if (conversationId) {
        void client
          .listFreeConversationMessages(conversationId)
          .then(setMessages)
          .catch(() => undefined);
      }
      setStatus('A resposta não foi concluída. Sua mensagem continua no campo de texto.');
    } finally {
      setIsSending(false);
    }
  }

  async function interrupt() {
    if (!conversationId) return;
    try {
      await client.interruptFreeChat(conversationId);
      setStatus('Interrupção solicitada.');
    } catch {
      setStatus('Não foi possível interromper a resposta atual.');
    }
  }

  function applySuggestion(prompt: string) {
    setDraft(prompt);
    requestAnimationFrame(() => composerRef.current?.focus());
  }

  const activeConversation = conversations.find((item) => item.id === conversationId);
  const isLanding = !conversationId;

  return (
    <section aria-label="Início e chat" className={chatWorkspace}>
      <aside className={historyPanel}>
        <div className={historyHeader}>
          <div>
            <p className={historyLabel}>Biblioteca local</p>
            <h2 className={historyTitle}>Conversas</h2>
          </div>
          <Clock3 aria-hidden="true" className="size-4 text-orbit-workspace-muted" />
        </div>

        <button className={newChatButton} onClick={startConversation} type="button">
          <Plus aria-hidden="true" className="size-4" />
          Nova conversa
        </button>

        <nav aria-label="Conversas recentes" className={conversationList}>
          {conversations.map((conversation) => (
            <button
              aria-current={conversation.id === conversationId ? 'page' : undefined}
              className={cn(
                conversationButton,
                conversation.id === conversationId
                  ? conversationButtonActive
                  : conversationButtonIdle,
              )}
              key={conversation.id}
              onClick={() => void openConversation(conversation.id)}
              type="button"
            >
              <MessageSquareText aria-hidden="true" className="mt-0.5 size-3.5 shrink-0" />
              <span className="truncate">{conversation.title}</span>
            </button>
          ))}
        </nav>

        {conversations.length === 0 ? (
          <div className={emptyHistory}>
            <Sparkles aria-hidden="true" className={emptyHistoryIcon} />
            <p>Suas conversas vão aparecer aqui.</p>
          </div>
        ) : null}
      </aside>

      <div className={chatBody}>
        {isLanding ? (
          <div className={hero}>
            <div aria-hidden="true" className={heroOrbitalGlow} />
            <div className="relative z-10">
              <p className={heroEyebrow}>
                <Atom aria-hidden="true" className="size-3.5" />
                Workspace local · pronto
              </p>
              <h1 className={heroTitle}>O que vamos colocar em órbita?</h1>
              <p className={heroDescription}>
                Comece por uma pergunta. O contexto fica perto enquanto a ideia ganha forma, tarefas
                e código.
              </p>

              <ChatComposer
                initialDraft={draft}
                key={draft}
                isSending={isSending}
                onInterrupt={interrupt}
                onSend={async (content) => send(content)}
              />

              <div aria-label="Sugestões para começar" className={promptGrid}>
                {promptSuggestions.map(({ description, icon: Icon, prompt, title }) => (
                  <button
                    className={promptCard}
                    key={title}
                    onClick={() => applySuggestion(prompt)}
                    type="button"
                  >
                    <Icon aria-hidden="true" className={promptIcon} />
                    <span>
                      <span className={promptTitle}>{title}</span>
                      <span className={promptDescription}>{description}</span>
                    </span>
                  </button>
                ))}
              </div>
            </div>
          </div>
        ) : (
          <>
            <header className={chatHeader}>
              <div className={chatHeaderCopy}>
                <p className={chatMode}>
                  <span aria-hidden="true" className="size-1.5 rounded-full bg-orbit-accent" />
                  Exploração livre
                </p>
                <h1 className={chatHeaderTitle}>{activeConversation?.title ?? 'Conversa'}</h1>
              </div>
              <span className="text-xs text-orbit-workspace-muted">Contexto local</span>
            </header>

            <ol aria-label="Mensagens do chat" className={messageList}>
              {messages.map((message) => (
                <li
                  className={message.author === 'user' ? userMessage : assistantMessage}
                  key={message.id}
                >
                  {message.author === 'assistant' ? (
                    <span
                      aria-hidden="true"
                      className="mt-1 size-2 shrink-0 rounded-full bg-orbit-accent"
                    />
                  ) : null}
                  <p className="whitespace-pre-wrap">{message.content}</p>
                </li>
              ))}
              <li aria-hidden="true" className="h-px" ref={messagesEndRef} />
            </ol>

            <div className="px-4 pb-5 sm:px-8">
              <ChatComposer
                compact
                initialDraft={draft}
                key={draft}
                isSending={isSending}
                onInterrupt={interrupt}
                onSend={async (content) => send(content)}
              />
            </div>
          </>
        )}

        {status ? (
          <p className={statusMessage} role="status">
            {status}
          </p>
        ) : null}
      </div>
    </section>
  );
}
