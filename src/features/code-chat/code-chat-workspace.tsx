import { useEffect, useMemo, useRef, useState } from 'react';
import { Boxes, FolderGit2, GitBranch, GitFork, Import, LockKeyhole, Plus } from 'lucide-react';
import { useTranslation } from 'react-i18next';

import type {
  CodeRepository,
  CodeWork,
  CodeWorktree,
  FreeChatStreamEvent,
  FreeChatTurn,
  FreeConversation,
  FreeConversationMessage,
  RepositoryConversation,
  ProjectWorktreePreview,
  RepositoryImportPreview,
} from '@/app/orbit-client';
import { ChatComposer } from '@/features/free-chat/components/chat-composer/chat-composer';
import { MarkdownMessage } from '@/features/free-chat/components/markdown-message/markdown-message';
import { StreamingAssistantMessage } from '@/features/free-chat/components/streaming-assistant-message/streaming-assistant-message';
import { defaultCodexModelId } from '@/features/free-chat/codex-model-options';
import {
  emptyMessages,
  useFreeConversationMessages,
  useInterruptFreeChat,
  useSendFreeChatMessage,
  useUpdateFreeConversationModel,
} from '@/features/free-chat/hooks/use-free-chat';
import { WorkspaceSidebarPortal } from '@/app/shell/workspace-sidebar-portal';
import { cn } from '@/shared/lib/cn';
import { ConfirmationDialog } from '@/shared/ui/confirmation-dialog/confirmation-dialog';

import {
  useCodeRepositories,
  useCodeWork,
  useCreateCodeWork,
  useConfirmRepositoryImport,
  useOpenRepositoryConversation,
  useOpenWorktreeConversation,
  usePreviewRepositoryImport,
  useProjectWorktrees,
} from './hooks/use-code-repositories';
import {
  codeChatBody,
  codeChatHeader,
  codeChatMode,
  codeChatTitle,
  codeComposerWrap,
  codeContextItem,
  codeContextPreview,
  codeLanding,
  codeLandingDescription,
  codeLandingIcon,
  codeLandingTitle,
  codeWorkspace,
  importButton,
  navigationBranch,
  navigationHeader,
  navigationLabel,
  navigationPanel,
  repositoryButton,
  repositoryButtonActive,
  repositoryButtonIdle,
  repositoryList,
  statusMessage,
} from './code-chat.styles';

export type CodeChatClient = {
  listCodeWork?(): Promise<CodeWork[]>;
  createCodeWork?(input: {
    title: string;
    objective: string;
    workType: CodeWork['workType'];
    projectIds: string[];
  }): Promise<CodeWork>;
  listProjectWorktrees?(projectId: string): Promise<CodeWorktree[]>;
  previewProjectWorktree?(input: {
    projectId: string;
    title: string;
    branch: string;
  }): Promise<ProjectWorktreePreview>;
  confirmProjectWorktree?(input: { previewId: string }): Promise<CodeWorktree>;
  openWorktreeConversation?(input: {
    environmentId: string;
    modelId: string;
  }): Promise<RepositoryConversation>;
  listWorktreeConversationMessages?(conversationId: string): Promise<FreeConversationMessage[]>;
  sendWorktreeChatMessage?(
    input: { conversationId: string; content: string },
    onEvent: (event: FreeChatStreamEvent) => void,
  ): Promise<FreeChatTurn>;
  interruptWorktreeChat?(conversationId: string): Promise<'interrupt_requested'>;
  openWorkConversation?(input: {
    workId: string;
    modelId: string;
  }): Promise<RepositoryConversation>;
  listWorkConversationMessages?(conversationId: string): Promise<FreeConversationMessage[]>;
  sendWorkChatMessage?(
    input: { conversationId: string; content: string },
    onEvent: (event: FreeChatStreamEvent) => void,
  ): Promise<FreeChatTurn>;
  interruptWorkChat?(conversationId: string): Promise<'interrupt_requested'>;
  confirmRepositoryImport(input: { previewId: string }): Promise<CodeRepository>;
  interruptRepositoryChat(conversationId: string): Promise<'interrupt_requested'>;
  listCodeRepositories(): Promise<CodeRepository[]>;
  listRepositoryConversationMessages(conversationId: string): Promise<FreeConversationMessage[]>;
  openRepositoryConversation(input: {
    repositoryId: string;
    modelId: string;
  }): Promise<RepositoryConversation>;
  previewRepositoryImport(): Promise<RepositoryImportPreview | undefined>;
  sendRepositoryChatMessage(
    input: { conversationId: string; content: string },
    onEvent: (event: FreeChatStreamEvent) => void,
  ): Promise<FreeChatTurn>;
  updateFreeConversationModel(input: { id: string; modelId: string }): Promise<FreeConversation>;
};

type Notice = 'importError' | 'interruptError' | 'openError' | 'sendError';

export function CodeChatWorkspace({ client }: { client: CodeChatClient }) {
  const { t } = useTranslation();
  const [repositoryId, setRepositoryId] = useState<string>();
  const [worktreePreview, setWorktreePreview] = useState<ProjectWorktreePreview>();
  const [worktreeTitle, setWorktreeTitle] = useState('');
  const [showWorktreeForm, setShowWorktreeForm] = useState(false);
  const [showWorkForm, setShowWorkForm] = useState(false);
  const [workTitle, setWorkTitle] = useState('');
  const [workObjective, setWorkObjective] = useState('');
  const [workType, setWorkType] = useState<CodeWork['workType']>('feature');
  const [workProjectIds, setWorkProjectIds] = useState<string[]>([]);
  const [conversation, setConversation] = useState<RepositoryConversation>();
  const [importPreview, setImportPreview] = useState<RepositoryImportPreview>();
  const [draft, setDraft] = useState('');
  const [notice, setNotice] = useState<Notice>();
  const messagesEndRef = useRef<HTMLLIElement>(null);

  const repositoriesQuery = useCodeRepositories(client);
  const repositories = repositoriesQuery.data ?? [];
  const activeRepositoryId = repositoryId ?? repositories[0]?.id;
  const activeRepository = repositories.find((item) => item.id === activeRepositoryId);
  const previewImport = usePreviewRepositoryImport(client);
  const confirmImport = useConfirmRepositoryImport(client);
  const openConversation = useOpenRepositoryConversation(client);
  const worktreeClient = useMemo(
    () => ({
      listProjectWorktrees: (id: string) =>
        client.listProjectWorktrees?.(id) ?? Promise.resolve([]),
      openWorktreeConversation: (input: { environmentId: string; modelId: string }) =>
        client.openWorktreeConversation!(input),
    }),
    [client],
  );
  const worktreesQuery = useProjectWorktrees(worktreeClient, activeRepositoryId);
  const worktrees = worktreesQuery.data ?? [];
  const activeWorktree = worktrees.find(
    (item) => conversation?.scope === 'worktree' && item.id === conversation.targetId,
  );
  const activeContextTitle = activeWorktree?.title ?? activeRepository?.name;
  const activeContextBranch = activeWorktree?.branch ?? activeRepository?.branch;
  const activeContextState = activeWorktree?.state ?? activeRepository?.state;
  const isWritable = conversation?.scope === 'worktree';
  const openWorktree = useOpenWorktreeConversation(worktreeClient);
  const workClient = useMemo(
    () => ({
      listCodeWork: () => client.listCodeWork?.() ?? Promise.resolve([]),
      createCodeWork: (input: {
        title: string;
        objective: string;
        workType: CodeWork['workType'];
        projectIds: string[];
      }) => client.createCodeWork!(input),
    }),
    [client],
  );
  const workQuery = useCodeWork(workClient);
  const createWorkMutation = useCreateCodeWork(workClient);
  const workItems = workQuery.data ?? [];
  const activeWork = workItems.find(
    (item) => conversation?.scope === 'work' && item.id === conversation.targetId,
  );
  const displayTitle = activeWork?.title ?? activeContextTitle;

  const repositoryChatClient = useMemo(
    () => ({
      interruptFreeChat: (conversationId: string) =>
        conversation?.scope === 'work'
          ? client.interruptWorkChat!(conversationId)
          : conversation?.scope === 'worktree'
            ? client.interruptWorktreeChat!(conversationId)
            : client.interruptRepositoryChat(conversationId),
      listFreeConversationMessages: (conversationId: string) =>
        conversation?.scope === 'work'
          ? client.listWorkConversationMessages!(conversationId)
          : conversation?.scope === 'worktree'
            ? client.listWorktreeConversationMessages!(conversationId)
            : client.listRepositoryConversationMessages(conversationId),
      sendFreeChatMessage: (
        input: { conversationId: string; content: string },
        onEvent: (event: FreeChatStreamEvent) => void,
      ) =>
        conversation?.scope === 'work'
          ? client.sendWorkChatMessage!(input, onEvent)
          : conversation?.scope === 'worktree'
            ? client.sendWorktreeChatMessage!(input, onEvent)
            : client.sendRepositoryChatMessage(input, onEvent),
      updateFreeConversationModel: (input: { id: string; modelId: string }) =>
        client.updateFreeConversationModel(input),
    }),
    [client, conversation?.scope],
  );
  const messagesQuery = useFreeConversationMessages(
    repositoryChatClient,
    conversation?.id,
    Boolean(conversation),
  );
  const sendMessage = useSendFreeChatMessage(repositoryChatClient);
  const interruptChat = useInterruptFreeChat(repositoryChatClient);
  const updateModel = useUpdateFreeConversationModel(repositoryChatClient);
  const messages = messagesQuery.data ?? emptyMessages;
  const isStreamVisible =
    sendMessage.stream.conversationId === conversation?.id && sendMessage.stream.phase !== 'idle';

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView?.({
      behavior: sendMessage.isPending ? 'auto' : 'smooth',
      block: 'end',
    });
  }, [messages, sendMessage.isPending, sendMessage.stream.answer, sendMessage.stream.reasoning]);

  async function importRepository() {
    setNotice(undefined);
    try {
      const preview = await previewImport.mutateAsync();
      if (preview) setImportPreview(preview);
    } catch {
      setNotice('importError');
    }
  }

  async function confirmRepository() {
    if (!importPreview) return;
    try {
      const project = await confirmImport.mutateAsync(importPreview.id);
      setRepositoryId(project.id);
      setConversation(undefined);
      setImportPreview(undefined);
    } catch {
      setImportPreview(undefined);
      setNotice('importError');
    }
  }

  async function selectRepository(repository: CodeRepository) {
    setRepositoryId(repository.id);
    setConversation(undefined);
    setNotice(undefined);
    try {
      setConversation(
        await openConversation.mutateAsync({
          repositoryId: repository.id,
          modelId: defaultCodexModelId,
        }),
      );
    } catch {
      setNotice('openError');
    }
  }

  async function selectWorktree(worktree: CodeWorktree) {
    setRepositoryId(worktree.projectId);
    setConversation(undefined);
    setNotice(undefined);
    try {
      setConversation(
        await openWorktree.mutateAsync({
          environmentId: worktree.id,
          modelId: defaultCodexModelId,
        }),
      );
    } catch {
      setNotice('openError');
    }
  }

  async function createWorktree() {
    if (
      !activeRepositoryId ||
      !worktreeTitle.trim() ||
      !client.previewProjectWorktree ||
      !client.confirmProjectWorktree
    )
      return;
    setNotice(undefined);
    try {
      const preview = await client.previewProjectWorktree({
        projectId: activeRepositoryId,
        title: worktreeTitle.trim(),
        branch: '',
      });
      setWorktreePreview(preview);
    } catch {
      setNotice('importError');
    }
  }

  async function confirmWorktreeCreation() {
    if (!worktreePreview || !client.confirmProjectWorktree) return;
    try {
      const worktree = await client.confirmProjectWorktree({ previewId: worktreePreview.id });
      setWorktreePreview(undefined);
      setWorktreeTitle('');
      setShowWorktreeForm(false);
      await worktreesQuery.refetch();
      await selectWorktree(worktree);
    } catch {
      setWorktreePreview(undefined);
      setNotice('importError');
    }
  }

  async function selectWork(work: CodeWork) {
    if (!client.openWorkConversation) return;
    setConversation(undefined);
    setNotice(undefined);
    try {
      setConversation(
        await client.openWorkConversation({ workId: work.id, modelId: defaultCodexModelId }),
      );
    } catch {
      setNotice('openError');
    }
  }

  async function createWork() {
    const projectIds = workProjectIds.length
      ? workProjectIds
      : activeRepositoryId
        ? [activeRepositoryId]
        : [];
    if (!workTitle.trim() || !workObjective.trim() || !projectIds.length) return;
    try {
      await createWorkMutation.mutateAsync({
        title: workTitle.trim(),
        objective: workObjective.trim(),
        workType,
        projectIds,
      });
      setWorkTitle('');
      setWorkObjective('');
      setWorkProjectIds([]);
      setShowWorkForm(false);
    } catch {
      setNotice('importError');
    }
  }

  async function send(rawContent: string) {
    const content = rawContent.trim();
    if (!conversation || !content || sendMessage.isPending) return;
    setDraft('');
    setNotice(undefined);
    try {
      await sendMessage.mutateAsync({ conversationId: conversation.id, content });
    } catch {
      setDraft(content);
      setNotice('sendError');
    }
  }

  async function interrupt() {
    if (!conversation) return;
    try {
      await interruptChat.mutateAsync(conversation.id);
    } catch {
      setNotice('interruptError');
    }
  }

  async function changeModel(modelId: string) {
    if (!conversation) return;
    try {
      await updateModel.mutateAsync({ id: conversation.id, modelId });
      setConversation((current) => (current ? { ...current, modelId } : current));
    } catch {
      setNotice('sendError');
    }
  }

  const loading =
    repositoriesQuery.isFetching ||
    previewImport.isPending ||
    confirmImport.isPending ||
    openConversation.isPending;
  const status = notice
    ? t(`codeChat.${notice}`)
    : loading
      ? t('common.loading')
      : repositoriesQuery.isError
        ? t('codeChat.loadError')
        : undefined;

  return (
    <section aria-label={t('codeChat.ariaLabel')} className={codeWorkspace}>
      <WorkspaceSidebarPortal>
        <div className={navigationPanel}>
          <div className={navigationHeader}>
            <div>
              <p className={navigationLabel}>{t('codeChat.code')}</p>
              <h2 className="mt-0.5 text-sm font-semibold text-orbit-workspace-text">
                {t('codeChat.projects')}
              </h2>
            </div>
            <Boxes aria-hidden="true" className="size-4 text-orbit-workspace-muted" />
          </div>

          <button className={importButton} onClick={() => void importRepository()} type="button">
            <Import aria-hidden="true" className="size-4" />
            {t('codeChat.importProject')}
          </button>

          <nav aria-label={t('codeChat.projectNavigation')} className={repositoryList}>
            {repositories.map((repository) => (
              <div className="relative" key={repository.id}>
                <button
                  aria-current={
                    conversation?.scope === 'repository' && repository.id === conversation.targetId
                      ? 'page'
                      : undefined
                  }
                  className={cn(
                    repositoryButton,
                    conversation?.scope === 'repository' && repository.id === conversation.targetId
                      ? repositoryButtonActive
                      : repositoryButtonIdle,
                  )}
                  onClick={() => void selectRepository(repository)}
                  type="button"
                >
                  <span className={navigationBranch} />
                  <FolderGit2 aria-hidden="true" className="size-4 shrink-0" />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-medium">{repository.name}</span>
                    <span className="mt-0.5 block truncate text-[0.65rem] opacity-70">
                      {repository.branch}
                    </span>
                  </span>
                </button>
                {repository.id === activeRepositoryId ? (
                  <div className="ml-5 border-l border-orbit-workspace-border pl-2">
                    {worktrees.map((worktree) => (
                      <button
                        aria-current={worktree.id === conversation?.targetId ? 'page' : undefined}
                        className={cn(
                          repositoryButton,
                          worktree.id === conversation?.targetId
                            ? repositoryButtonActive
                            : repositoryButtonIdle,
                        )}
                        key={worktree.id}
                        onClick={() => void selectWorktree(worktree)}
                        type="button"
                      >
                        <GitBranch aria-hidden="true" className="size-3.5 shrink-0" />
                        <span className="min-w-0 flex-1">
                          <span className="block truncate font-medium">{worktree.title}</span>
                          <span className="mt-0.5 block truncate text-[0.65rem] opacity-70">
                            {worktree.branch}
                          </span>
                        </span>
                      </button>
                    ))}
                    <button
                      className="flex w-full items-center gap-2 rounded-orbit-md px-2.5 py-2 text-left text-xs font-medium text-orbit-accent hover:bg-orbit-accent/10"
                      onClick={() => setShowWorktreeForm((current) => !current)}
                      type="button"
                    >
                      <Plus aria-hidden="true" className="size-3.5" />
                      {t('codeChat.newWorktree')}
                    </button>
                  </div>
                ) : null}
              </div>
            ))}
          </nav>

          {showWorktreeForm && activeRepository ? (
            <div className="mt-3 space-y-2 rounded-orbit-md border border-orbit-workspace-border bg-orbit-workspace-raised p-3">
              <label className="block text-[0.68rem] font-medium text-orbit-workspace-muted">
                {t('codeChat.worktreeTitle')}
                <input
                  className="mt-1 w-full rounded-orbit-sm border border-orbit-workspace-border bg-orbit-workspace-subtle px-2.5 py-2 text-xs text-orbit-workspace-text outline-none focus:border-orbit-accent"
                  onChange={(event) => setWorktreeTitle(event.target.value)}
                  placeholder={t('codeChat.worktreeTitlePlaceholder')}
                  value={worktreeTitle}
                />
              </label>
              <button
                className="w-full rounded-orbit-sm bg-orbit-accent px-3 py-2 text-xs font-semibold text-white disabled:opacity-40"
                disabled={!worktreeTitle.trim()}
                onClick={() => void createWorktree()}
                type="button"
              >
                {t('codeChat.reviewWorktree')}
              </button>
            </div>
          ) : null}

          {!repositories.length && !loading ? (
            <p className="mt-8 px-3 text-center text-xs leading-5 text-orbit-workspace-muted">
              {t('codeChat.projectsEmpty')}
            </p>
          ) : null}

          <div className="mt-4 border-t border-orbit-workspace-border pt-4">
            <div className="flex items-center justify-between px-2">
              <p className={navigationLabel}>{t('codeChat.work')}</p>
              <button
                aria-label={t('codeChat.newWork')}
                className="grid size-6 place-items-center rounded-orbit-sm text-orbit-accent hover:bg-orbit-accent/10"
                onClick={() => setShowWorkForm((current) => !current)}
                type="button"
              >
                <Plus aria-hidden="true" className="size-3.5" />
              </button>
            </div>
            <div className="mt-2 space-y-1">
              {workItems.map((work) => (
                <button
                  aria-current={
                    conversation?.scope === 'work' && conversation.targetId === work.id
                      ? 'page'
                      : undefined
                  }
                  className={cn(
                    'w-full rounded-orbit-md border px-3 py-2 text-left text-xs transition',
                    conversation?.scope === 'work' && conversation.targetId === work.id
                      ? 'border-orbit-accent/40 bg-orbit-accent/10'
                      : 'border-orbit-workspace-border hover:bg-orbit-workspace-raised',
                  )}
                  key={work.id}
                  onClick={() => void selectWork(work)}
                  type="button"
                >
                  <span className="block truncate font-medium text-orbit-workspace-text">
                    {work.title}
                  </span>
                  <span className="mt-0.5 block text-[0.65rem] uppercase tracking-wide text-orbit-workspace-muted">
                    {work.workType} · {work.projectIds.length} Projects
                  </span>
                </button>
              ))}
            </div>
            {showWorkForm ? (
              <div className="mt-2 space-y-2 rounded-orbit-md border border-orbit-workspace-border bg-orbit-workspace-raised p-3">
                <input
                  aria-label={t('codeChat.workTitle')}
                  className="w-full rounded-orbit-sm border border-orbit-workspace-border bg-orbit-workspace-subtle px-2.5 py-2 text-xs text-orbit-workspace-text outline-none focus:border-orbit-accent"
                  onChange={(event) => setWorkTitle(event.target.value)}
                  placeholder={t('codeChat.workTitle')}
                  value={workTitle}
                />
                <select
                  aria-label={t('codeChat.workType')}
                  className="w-full rounded-orbit-sm border border-orbit-workspace-border bg-orbit-workspace-subtle px-2.5 py-2 text-xs text-orbit-workspace-text outline-none focus:border-orbit-accent"
                  onChange={(event) => setWorkType(event.target.value as CodeWork['workType'])}
                  value={workType}
                >
                  <option value="feature">Feature</option>
                  <option value="bug">Bug</option>
                  <option value="refactor">Refactor</option>
                  <option value="chore">Chore</option>
                </select>
                <textarea
                  aria-label={t('codeChat.workObjective')}
                  className="w-full resize-none rounded-orbit-sm border border-orbit-workspace-border bg-orbit-workspace-subtle px-2.5 py-2 text-xs text-orbit-workspace-text outline-none focus:border-orbit-accent"
                  onChange={(event) => setWorkObjective(event.target.value)}
                  placeholder={t('codeChat.workObjective')}
                  rows={2}
                  value={workObjective}
                />
                <fieldset className="space-y-1">
                  <legend className="text-[0.65rem] text-orbit-workspace-muted">
                    {t('codeChat.workProjects')}
                  </legend>
                  {repositories.map((project) => (
                    <label
                      className="flex items-center gap-2 text-[0.68rem] text-orbit-workspace-text"
                      key={project.id}
                    >
                      <input
                        checked={workProjectIds.includes(project.id)}
                        onChange={(event) =>
                          setWorkProjectIds((current) =>
                            event.target.checked
                              ? [...current, project.id]
                              : current.filter((id) => id !== project.id),
                          )
                        }
                        type="checkbox"
                      />
                      {project.name}
                    </label>
                  ))}
                </fieldset>
                <button
                  className="w-full rounded-orbit-sm bg-orbit-accent px-3 py-2 text-xs font-semibold text-white disabled:opacity-40"
                  disabled={
                    !workTitle.trim() ||
                    !workObjective.trim() ||
                    (!workProjectIds.length && !activeRepositoryId)
                  }
                  onClick={() => void createWork()}
                  type="button"
                >
                  {t('codeChat.createWork')}
                </button>
              </div>
            ) : null}
          </div>
        </div>
      </WorkspaceSidebarPortal>
      <div className={codeChatBody}>
        {conversation && (activeRepository || activeWork) ? (
          <>
            <header className={codeChatHeader}>
              <div className="min-w-0">
                <p className={codeChatMode}>
                  <span aria-hidden="true" className="size-1.5 rounded-full bg-orbit-success" />
                  {conversation.scope === 'work'
                    ? t('codeChat.workChat')
                    : isWritable
                      ? t('codeChat.worktreeChat')
                      : t('codeChat.projectChat')}
                </p>
                <h1 className={codeChatTitle}>{displayTitle}</h1>
              </div>
              <div className="flex items-center gap-2 text-xs text-orbit-workspace-muted">
                {!activeWork && activeContextBranch ? (
                  <span className="hidden rounded-full border border-orbit-workspace-border px-2.5 py-1 sm:inline">
                    {activeContextBranch}
                  </span>
                ) : null}
                {!activeWork && activeContextState ? (
                  <span
                    className="hidden rounded-full border border-orbit-workspace-border px-2.5 py-1 md:inline"
                    title={t('codeChat.gitState')}
                  >
                    {t(`codeChat.gitStates.${activeContextState}`)}
                  </span>
                ) : null}
                <span>
                  {conversation.scope === 'work'
                    ? t('codeChat.coordination')
                    : isWritable
                      ? t('codeChat.workspaceWrite')
                      : t('codeChat.readOnly')}
                </span>
              </div>
            </header>
            <ol
              aria-label={t('codeChat.messages')}
              className="mx-auto flex min-h-0 w-full max-w-3xl flex-1 flex-col gap-7 overflow-y-auto px-4 py-8 sm:px-8"
            >
              {messages.map((message) => (
                <li
                  className={
                    message.author === 'user'
                      ? 'max-w-[85%] self-end rounded-[1rem] rounded-br-sm bg-orbit-user-message px-4 py-3 text-sm leading-6 text-orbit-workspace-text'
                      : 'flex max-w-[92%] items-start gap-3 self-start text-sm leading-7 text-orbit-workspace-text'
                  }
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
            <div className={codeComposerWrap}>
              <ChatComposer
                compact
                initialDraft={draft}
                isSending={sendMessage.isPending}
                key={`${conversation.id}-${draft}`}
                modelId={conversation.modelId}
                onInterrupt={interrupt}
                onModelChange={(modelId) => void changeModel(modelId)}
                onSend={send}
              />
            </div>
          </>
        ) : (
          <div className={codeLanding}>
            <div>
              <span aria-hidden="true" className={codeLandingIcon}>
                <GitFork className="size-5" />
              </span>
              <h1 className={codeLandingTitle}>{t('codeChat.landingTitle')}</h1>
              <p className={codeLandingDescription}>{t('codeChat.landingDescription')}</p>
              <div className={codeContextPreview}>
                <span className={codeContextItem}>
                  <FolderGit2 aria-hidden="true" className="size-3.5" />
                  {t('codeChat.repository')}
                </span>
                <span className={codeContextItem}>
                  <GitBranch aria-hidden="true" className="size-3.5" />
                  {t('codeChat.branch')}
                </span>
                <span className={codeContextItem}>
                  <LockKeyhole aria-hidden="true" className="size-3.5" />
                  {t('codeChat.approvals')}
                </span>
              </div>
            </div>
          </div>
        )}
        {status ? (
          <p className={statusMessage} role="status">
            {status}
          </p>
        ) : null}
      </div>
      <ConfirmationDialog
        cancelLabel={t('common.cancel')}
        confirmLabel={t('codeChat.confirmImport')}
        description={t('codeChat.importDescription', {
          branch: importPreview?.branch ?? '',
          name: importPreview?.name ?? '',
        })}
        onConfirm={() => void confirmRepository()}
        onOpenChange={(open) => {
          if (!open) setImportPreview(undefined);
        }}
        open={Boolean(importPreview)}
        title={t('codeChat.importTitle')}
      />{' '}
      <ConfirmationDialog
        cancelLabel={t('common.cancel')}
        confirmLabel={t('codeChat.createWorktree')}
        description={t('codeChat.worktreePreviewDescription', {
          branch: worktreePreview?.branch ?? '',
          name: worktreePreview?.projectName ?? '',
        })}
        onConfirm={() => void confirmWorktreeCreation()}
        onOpenChange={(open) => {
          if (!open) setWorktreePreview(undefined);
        }}
        open={Boolean(worktreePreview)}
        title={t('codeChat.worktreePreviewTitle')}
      />
    </section>
  );
}
