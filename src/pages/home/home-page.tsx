import { useEffect, useRef, useState } from 'react';
import {
  Atom,
  Clock3,
  Lightbulb,
  MessageSquareText,
  Orbit,
  Plus,
  Sparkles,
  Trash2,
} from 'lucide-react';
import { useTranslation } from 'react-i18next';

import { ChatComposer } from '@/features/free-chat/components/chat-composer/chat-composer';
import { StreamingAssistantMessage } from '@/features/free-chat/components/streaming-assistant-message/streaming-assistant-message';
import { MarkdownMessage } from '@/features/free-chat/components/markdown-message/markdown-message';
import { defaultCodexModelId } from '@/features/free-chat/codex-model-options';
import type { FreeChatClient } from '@/features/free-chat/free-chat-client';
import {
  useCreateFreeConversation,
  useDeleteFreeConversation,
  useFreeConversationMessages,
  useFreeConversations,
  useInterruptFreeChat,
  usePreviewDeleteFreeConversation,
  useSendFreeChatMessage,
  useUpdateFreeConversationModel,
  emptyMessages,
} from '@/features/free-chat/hooks/use-free-chat';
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
} from '@/features/free-chat/free-chat.styles';
import { WorkspaceSidebarPortal } from '@/app/shell/workspace-sidebar-portal';
import { cn } from '@/shared/lib/cn';
import { ConfirmationDialog } from '@/shared/ui/confirmation-dialog/confirmation-dialog';
import type { DeleteFreeConversationPreview } from '@/app/orbit-client';

export type HomePageClient = FreeChatClient;

type PromptSuggestion = {
  description: string;
  icon: typeof Lightbulb;
  prompt: string;
  title: string;
};

type Notice =
  | 'assistantInterrupted'
  | 'deleteError'
  | 'interrupted'
  | 'interruptError'
  | 'modelError'
  | 'sendError';

function conversationTitle(content: string, fallbackTitle: string) {
  const firstLine = content.trim().split('\n')[0] || fallbackTitle;
  return firstLine.length > 48 ? `${firstLine.slice(0, 45)}…` : firstLine;
}

export function HomePage({ client }: { client: HomePageClient }) {
  const { t } = useTranslation();
  const [conversationId, setConversationId] = useState<string>();
  const [shouldLoadMessages, setShouldLoadMessages] = useState(false);
  const [draft, setDraft] = useState('');
  const [notice, setNotice] = useState<Notice>();
  const [newConversationModelId, setNewConversationModelId] = useState(defaultCodexModelId);
  const [deletePreview, setDeletePreview] = useState<DeleteFreeConversationPreview>();
  const messagesEndRef = useRef<HTMLLIElement>(null);
  const conversationsQuery = useFreeConversations(client);
  const messagesQuery = useFreeConversationMessages(client, conversationId, shouldLoadMessages);
  const createConversation = useCreateFreeConversation(client);
  const sendMessage = useSendFreeChatMessage(client);
  const interruptChat = useInterruptFreeChat(client);
  const updateModel = useUpdateFreeConversationModel(client);
  const previewDelete = usePreviewDeleteFreeConversation(client);
  const deleteConversation = useDeleteFreeConversation(client);
  const conversations = conversationsQuery.data ?? [];
  const messages = messagesQuery.data ?? emptyMessages;
  const isSending = createConversation.isPending || sendMessage.isPending || updateModel.isPending;
  const isStreamVisible =
    sendMessage.stream.conversationId === conversationId && sendMessage.stream.phase !== 'idle';
  const promptSuggestions: readonly PromptSuggestion[] = [
    {
      icon: Lightbulb,
      title: t('chat.suggestionExploreTitle'),
      description: t('chat.suggestionExploreDescription'),
      prompt: t('chat.suggestionExplorePrompt'),
    },
    {
      icon: Orbit,
      title: t('chat.suggestionPlanTitle'),
      description: t('chat.suggestionPlanDescription'),
      prompt: t('chat.suggestionPlanPrompt'),
    },
    {
      icon: MessageSquareText,
      title: t('chat.suggestionResumeTitle'),
      description: t('chat.suggestionResumeDescription'),
      prompt: t('chat.suggestionResumePrompt'),
    },
  ];

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView?.({
      behavior: sendMessage.isPending ? 'auto' : 'smooth',
      block: 'end',
    });
  }, [messages, sendMessage.isPending, sendMessage.stream.answer, sendMessage.stream.reasoning]);

  function startConversation() {
    setConversationId(undefined);
    setShouldLoadMessages(false);
    setDraft('');
    setNewConversationModelId(defaultCodexModelId);
    setNotice(undefined);
  }

  async function send(rawContent: string) {
    const content = rawContent.trim();
    if (!content || isSending) return;

    setDraft('');
    setNotice(undefined);

    try {
      let activeConversationId = conversationId;
      if (!activeConversationId) {
        const conversation = await createConversation.mutateAsync({
          title: conversationTitle(content, t('chat.conversationTitleFallback')),
          modelId: newConversationModelId,
        });
        activeConversationId = conversation.id;
        setShouldLoadMessages(false);
        setConversationId(activeConversationId);
      }

      const turn = await sendMessage.mutateAsync({
        conversationId: activeConversationId,
        content,
      });
      if (turn.status === 'interrupted') setNotice('assistantInterrupted');
    } catch {
      setDraft(content);
      setNotice('sendError');
    }
  }

  async function interrupt() {
    const activeConversationId = sendMessage.stream.conversationId ?? conversationId;
    if (!activeConversationId) return;

    try {
      await interruptChat.mutateAsync(activeConversationId);
      setNotice('interrupted');
    } catch {
      setNotice('interruptError');
    }
  }

  function applySuggestion(prompt: string) {
    setDraft(prompt);
  }

  const activeConversation = conversations.find((item) => item.id === conversationId);
  const selectedModelId = activeConversation?.modelId ?? newConversationModelId;

  async function changeModel(modelId: string) {
    setNotice(undefined);
    if (!activeConversation) {
      setNewConversationModelId(modelId);
      return;
    }
    try {
      await updateModel.mutateAsync({ id: activeConversation.id, modelId });
    } catch {
      setNotice('modelError');
    }
  }

  async function requestDelete() {
    if (!activeConversation || sendMessage.isPending) return;
    setNotice(undefined);
    try {
      setDeletePreview(await previewDelete.mutateAsync(activeConversation.id));
    } catch {
      setNotice('deleteError');
    }
  }

  async function confirmDelete() {
    if (!deletePreview) return;
    try {
      await deleteConversation.mutateAsync(deletePreview.id);
      setDeletePreview(undefined);
      setConversationId(undefined);
      setShouldLoadMessages(false);
      setDraft('');
    } catch {
      setDeletePreview(undefined);
      setNotice('deleteError');
    }
  }
  const isLanding = !conversationId;
  const status = notice
    ? t(`chat.${notice}`)
    : sendMessage.stream.phase === 'answering'
      ? t('chat.responding')
      : sendMessage.isPending || createConversation.isPending
        ? t('chat.thinking')
        : messagesQuery.isFetching
          ? t('chat.loadingConversation')
          : messagesQuery.isError
            ? t('chat.openError')
            : conversationsQuery.isError
              ? t('chat.loadError')
              : undefined;

  return (
    <section aria-label={t('chat.ariaLabel')} className={chatWorkspace}>
      <WorkspaceSidebarPortal>
        <div className={historyPanel}>
          <div className={historyHeader}>
            <div>
              <p className={historyLabel}>{t('chat.library')}</p>
              <h2 className={historyTitle}>{t('chat.conversations')}</h2>
            </div>
            <Clock3 aria-hidden="true" className="size-4 text-orbit-workspace-muted" />
          </div>

          <button className={newChatButton} onClick={startConversation} type="button">
            <Plus aria-hidden="true" className="size-4" />
            {t('chat.newConversation')}
          </button>

          <nav aria-label={t('chat.recentConversations')} className={conversationList}>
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
                onClick={() => {
                  setShouldLoadMessages(true);
                  setConversationId(conversation.id);
                  setNotice(undefined);
                }}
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
              <p>{t('chat.noConversations')}</p>
            </div>
          ) : null}
        </div>
      </WorkspaceSidebarPortal>

      <div className={chatBody}>
        {isLanding ? (
          <div className={hero}>
            <div aria-hidden="true" className={heroOrbitalGlow} />
            <div className="relative z-10">
              <p className={heroEyebrow}>
                <Atom aria-hidden="true" className="size-3.5" />
                {t('chat.readyWorkspace')}
              </p>
              <h1 className={heroTitle}>{t('chat.heroTitle')}</h1>
              <p className={heroDescription}>{t('chat.heroDescription')}</p>

              <ChatComposer
                initialDraft={draft}
                isSending={isSending}
                key={draft}
                modelId={selectedModelId}
                onInterrupt={interrupt}
                onModelChange={(modelId) => void changeModel(modelId)}
                onSend={send}
              />

              <div aria-label={t('chat.suggestions')} className={promptGrid}>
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
                  {t('chat.freeExploration')}
                </p>
                <h1 className={chatHeaderTitle}>
                  {activeConversation?.title ?? t('chat.conversationFallback')}
                </h1>
              </div>
              <div className="flex items-center gap-3">
                <span className="text-xs text-orbit-workspace-muted">{t('chat.contextLocal')}</span>
                <button
                  aria-label={t('chat.deleteConversation')}
                  className="grid size-8 place-items-center rounded-orbit-md text-orbit-workspace-muted transition hover:bg-orbit-workspace-subtle hover:text-orbit-danger focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus disabled:opacity-40"
                  disabled={sendMessage.isPending || previewDelete.isPending}
                  onClick={() => void requestDelete()}
                  type="button"
                >
                  <Trash2 aria-hidden="true" className="size-4" />
                </button>
              </div>
            </header>

            <ol aria-label={t('chat.messages')} className={messageList}>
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
                  {message.author === 'assistant' ? (
                    <MarkdownMessage content={message.content} />
                  ) : (
                    <p className="whitespace-pre-wrap">{message.content}</p>
                  )}
                </li>
              ))}
              {isStreamVisible ? <StreamingAssistantMessage stream={sendMessage.stream} /> : null}
              <li aria-hidden="true" className="h-px" ref={messagesEndRef} />
            </ol>

            <div className="px-4 pb-5 sm:px-8">
              <ChatComposer
                compact
                initialDraft={draft}
                isSending={isSending}
                key={draft}
                modelId={selectedModelId}
                onInterrupt={interrupt}
                onModelChange={(modelId) => void changeModel(modelId)}
                onSend={send}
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
      <ConfirmationDialog
        cancelLabel={t('common.cancel')}
        confirmLabel={t('chat.confirmDelete')}
        description={t('chat.deleteDescription', {
          count: deletePreview?.messageCount ?? 0,
          title: deletePreview?.title ?? '',
        })}
        onConfirm={() => void confirmDelete()}
        onOpenChange={(open) => {
          if (!open) setDeletePreview(undefined);
        }}
        open={Boolean(deletePreview)}
        title={t('chat.deleteTitle')}
      />
    </section>
  );
}
