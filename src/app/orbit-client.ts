import { Channel, invoke } from '@tauri-apps/api/core';

export type ContractVersion = 'v1';

export interface CommandResponse<TData> {
  data: TData;
  meta: {
    contractVersion: ContractVersion;
  };
}

export interface SystemStatus {
  applicationName: string;
  ready: boolean;
}

export interface RuntimeDiagnostic {
  message: string;
  runtime: 'codex';
  status: 'available' | 'unavailable';
  version?: string;
}

export interface OrbitCommandError {
  code: string;
  message: string;
  retryable: boolean;
}

export type InvokeCommand = <TResponse>(
  command: string,
  args?: Record<string, unknown>,
) => Promise<TResponse>;

export interface Project {
  id: string;
  name: string;
  status: 'active' | 'archived';
  updatedAtEpochMillis: number;
}

export interface Initiative {
  id: string;
  projectId: string;
  title: string;
  objective: string;
  status: string;
  updatedAtEpochMillis: number;
}

export interface CreateProjectRequest {
  name: string;
}

export interface CreateInitiativeRequest {
  projectId: string;
  title: string;
  objective: string;
}

export interface Brief {
  initiativeId: string;
  scope: string;
  outOfScope: string;
  acceptanceCriteria: string;
  risks: string;
  updatedAtEpochMillis: number;
}
export interface Decision {
  id: string;
  initiativeId: string;
  summary: string;
  rationale: string;
  decidedAtEpochMillis: number;
}
export interface Artifact {
  id: string;
  initiativeId: string;
  title: string;
  content: string;
  createdAtEpochMillis: number;
}
export interface TimelineEntry {
  id: string;
  initiativeId: string;
  actor: 'human' | 'agent' | 'integration';
  action: string;
  occurredAtEpochMillis: number;
}
export interface Task {
  id: string;
  initiativeId: string;
  title: string;
  status: 'todo' | 'in_progress' | 'done' | 'cancelled';
  priority: 'low' | 'normal' | 'high' | 'urgent';
  updatedAtEpochMillis: number;
}
export interface CodeRepository {
  id: string;
  name: string;
  branch: string;
  state: 'clean' | 'dirty' | 'missing';
}
export interface CodeWork {
  id: string;
  title: string;
  objective: string;
  workType: 'feature' | 'bug' | 'refactor' | 'chore';
  status: 'active' | 'completed' | 'archived';
  projectIds: string[];
  updatedAtEpochMillis: number;
}
export interface CodeWorktree {
  id: string;
  projectId: string;
  title: string;
  branch: string;
  state: 'clean' | 'dirty' | 'missing';
}
export interface ProjectWorktreePreview {
  id: string;
  projectId: string;
  projectName: string;
  title: string;
  branch: string;
  expiresAtEpochMillis: number;
}
export interface RepositoryImportPreview {
  id: string;
  name: string;
  branch: string;
  state: 'clean' | 'dirty' | 'missing';
  alreadyImported: boolean;
  expiresAtEpochMillis: number;
}
export interface RepositoryConversation {
  id: string;
  scope: 'repository' | 'worktree' | 'work';
  targetId: string;
  title: string;
  modelId: string;
  createdAtEpochMillis: number;
  updatedAtEpochMillis: number;
}
export interface CodeEnvironment {
  id: string;
  initiativeId: string;
  repositoryName: string;
  branch: string;
  state: 'clean' | 'dirty' | 'missing';
}
export interface WorktreePreview {
  id: string;
  action: 'create' | 'remove';
  branch: string;
  repositoryName: string;
  expiresAtEpochMillis: number;
  state: 'clean' | 'dirty' | 'missing';
}
export interface CodexAnalysis {
  executionId: string;
  status: 'completed' | 'failed' | 'recovery_required';
  activities: string[];
}
export interface CodexSession {
  id: string;
  initiativeId: string;
  environmentId: string;
  status: 'active' | 'completed' | 'failed' | 'interrupted' | 'recovery_required';
  startedAtEpochMillis: number;
  updatedAtEpochMillis: number;
}
export interface FreeConversation {
  id: string;
  scope: 'free';
  title: string;
  modelId: string;
  createdAtEpochMillis: number;
  updatedAtEpochMillis: number;
}
export interface DeleteFreeConversationPreview {
  id: string;
  title: string;
  messageCount: number;
}
export interface FreeConversationMessage {
  id: string;
  conversationId: string;
  author: 'user' | 'assistant';
  content: string;
  sequence: number;
  createdAtEpochMillis: number;
}
export interface FreeChatTurn {
  userMessage: FreeConversationMessage;
  assistantMessage?: FreeConversationMessage;
  status: 'completed' | 'interrupted';
}
export interface FreeChatStreamEvent {
  conversationId: string;
  kind:
    | 'started'
    | 'responding'
    | 'reasoning_delta'
    | 'answer_delta'
    | 'completed'
    | 'interrupted'
    | 'failed';
  delta?: string;
  occurredAtEpochMillis: number;
}

export class OrbitClientError extends Error {
  readonly code: string;
  readonly retryable: boolean;

  constructor(error: OrbitCommandError) {
    super(error.message);
    this.name = 'OrbitClientError';
    this.code = error.code;
    this.retryable = error.retryable;
  }
}

export function createOrbitClient(
  invokeCommand: InvokeCommand,
  createFreeChatChannel: () => Pick<Channel<FreeChatStreamEvent>, 'onmessage'> = () =>
    new Channel<FreeChatStreamEvent>(),
) {
  return {
    async getSystemStatus(): Promise<SystemStatus> {
      try {
        const response = await invokeCommand<CommandResponse<SystemStatus>>('get_system_status');

        return response.data;
      } catch (error: unknown) {
        throw new OrbitClientError(toOrbitCommandError(error));
      }
    },
    async getRuntimeDiagnostics(): Promise<RuntimeDiagnostic> {
      try {
        const response =
          await invokeCommand<CommandResponse<RuntimeDiagnostic>>('get_runtime_diagnostics');

        return response.data;
      } catch (error: unknown) {
        throw new OrbitClientError(toOrbitCommandError(error));
      }
    },
    async listProjects(): Promise<Project[]> {
      try {
        const response = await invokeCommand<CommandResponse<Project[]>>('list_projects');

        return response.data;
      } catch (error: unknown) {
        throw new OrbitClientError(toOrbitCommandError(error));
      }
    },
    async createProject(input: CreateProjectRequest): Promise<Project> {
      try {
        const response = await invokeCommand<CommandResponse<Project>>('create_project', { input });

        return response.data;
      } catch (error: unknown) {
        throw new OrbitClientError(toOrbitCommandError(error));
      }
    },
    async listInitiatives(projectId: string): Promise<Initiative[]> {
      try {
        const response = await invokeCommand<CommandResponse<Initiative[]>>('list_initiatives', {
          projectId,
        });

        return response.data;
      } catch (error: unknown) {
        throw new OrbitClientError(toOrbitCommandError(error));
      }
    },
    async createInitiative(input: CreateInitiativeRequest): Promise<Initiative> {
      try {
        const response = await invokeCommand<CommandResponse<Initiative>>('create_initiative', {
          input,
        });

        return response.data;
      } catch (error: unknown) {
        throw new OrbitClientError(toOrbitCommandError(error));
      }
    },
    async getBrief(initiativeId: string): Promise<Brief | undefined> {
      return invokeData<Brief | undefined>(invokeCommand, 'get_brief', { initiativeId });
    },
    async saveBrief(input: Omit<Brief, 'updatedAtEpochMillis'>): Promise<Brief> {
      return invokeData<Brief>(invokeCommand, 'save_brief', { input });
    },
    async listDecisions(initiativeId: string): Promise<Decision[]> {
      return invokeData<Decision[]>(invokeCommand, 'list_decisions', { initiativeId });
    },
    async recordDecision(input: {
      initiativeId: string;
      summary: string;
      rationale: string;
    }): Promise<Decision> {
      return invokeData<Decision>(invokeCommand, 'record_decision', { input });
    },
    async listArtifacts(initiativeId: string): Promise<Artifact[]> {
      return invokeData<Artifact[]>(invokeCommand, 'list_artifacts', { initiativeId });
    },
    async recordArtifact(input: {
      initiativeId: string;
      title: string;
      content: string;
    }): Promise<Artifact> {
      return invokeData<Artifact>(invokeCommand, 'record_artifact', { input });
    },
    async listTimeline(initiativeId: string): Promise<TimelineEntry[]> {
      return invokeData<TimelineEntry[]>(invokeCommand, 'list_timeline', {
        input: { initiativeId, offset: 0, limit: 50 },
      });
    },
    async listTasks(initiativeId: string): Promise<Task[]> {
      return invokeData<Task[]>(invokeCommand, 'list_tasks', { initiativeId });
    },
    async createTask(input: {
      initiativeId: string;
      title: string;
      priority: Task['priority'];
    }): Promise<Task> {
      return invokeData<Task>(invokeCommand, 'create_task', { input });
    },
    async transitionTask(input: { id: string; status: Task['status'] }): Promise<Task> {
      return invokeData<Task>(invokeCommand, 'transition_task', { input });
    },
    async connectCodeRepository(input: {
      projectId: string;
      repositoryPath: string;
    }): Promise<CodeRepository> {
      return invokeData<CodeRepository>(invokeCommand, 'connect_code_repository', { input });
    },
    async previewRepositoryImport(): Promise<RepositoryImportPreview | undefined> {
      return invokeData<RepositoryImportPreview | undefined>(
        invokeCommand,
        'preview_repository_import',
      );
    },
    async confirmRepositoryImport(input: { previewId: string }): Promise<CodeRepository> {
      return invokeData<CodeRepository>(invokeCommand, 'confirm_repository_import', { input });
    },
    async listCodeRepositories(): Promise<CodeRepository[]> {
      return invokeData<CodeRepository[]>(invokeCommand, 'list_code_repositories');
    },
    async listCodeWork(): Promise<CodeWork[]> {
      return invokeData<CodeWork[]>(invokeCommand, 'list_code_work');
    },
    async createCodeWork(input: {
      title: string;
      objective: string;
      workType: CodeWork['workType'];
      projectIds: string[];
    }): Promise<CodeWork> {
      return invokeData<CodeWork>(invokeCommand, 'create_code_work', { input });
    },
    async openWorkConversation(input: {
      workId: string;
      modelId: string;
    }): Promise<RepositoryConversation> {
      return invokeData<RepositoryConversation>(invokeCommand, 'open_work_conversation', { input });
    },
    async listWorkConversationMessages(conversationId: string): Promise<FreeConversationMessage[]> {
      return invokeData<FreeConversationMessage[]>(
        invokeCommand,
        'list_work_conversation_messages',
        { conversationId },
      );
    },
    async sendWorkChatMessage(
      input: { conversationId: string; content: string },
      onEvent: (event: FreeChatStreamEvent) => void,
    ): Promise<FreeChatTurn> {
      const eventChannel = createFreeChatChannel();
      eventChannel.onmessage = onEvent;
      return invokeData<FreeChatTurn>(invokeCommand, 'send_work_chat_message', {
        input,
        onEvent: eventChannel,
      });
    },
    async interruptWorkChat(conversationId: string): Promise<'interrupt_requested'> {
      const result = await invokeData<{ status: 'interrupt_requested' }>(
        invokeCommand,
        'interrupt_work_chat',
        { conversationId },
      );
      return result.status;
    },
    async listProjectWorktrees(projectId: string): Promise<CodeWorktree[]> {
      return invokeData<CodeWorktree[]>(invokeCommand, 'list_project_worktrees', { projectId });
    },
    async previewProjectWorktree(input: {
      projectId: string;
      title: string;
      branch: string;
    }): Promise<ProjectWorktreePreview> {
      return invokeData<ProjectWorktreePreview>(invokeCommand, 'preview_project_worktree', {
        input,
      });
    },
    async confirmProjectWorktree(input: { previewId: string }): Promise<CodeWorktree> {
      return invokeData<CodeWorktree>(invokeCommand, 'confirm_project_worktree', { input });
    },
    async openRepositoryConversation(input: {
      repositoryId: string;
      modelId: string;
    }): Promise<RepositoryConversation> {
      return invokeData<RepositoryConversation>(invokeCommand, 'open_repository_conversation', {
        input,
      });
    },
    async listRepositoryConversationMessages(
      conversationId: string,
    ): Promise<FreeConversationMessage[]> {
      return invokeData<FreeConversationMessage[]>(
        invokeCommand,
        'list_repository_conversation_messages',
        { conversationId },
      );
    },
    async sendRepositoryChatMessage(
      input: { conversationId: string; content: string },
      onEvent: (event: FreeChatStreamEvent) => void,
    ): Promise<FreeChatTurn> {
      const eventChannel = createFreeChatChannel();
      eventChannel.onmessage = onEvent;
      return invokeData<FreeChatTurn>(invokeCommand, 'send_repository_chat_message', {
        input,
        onEvent: eventChannel,
      });
    },
    async interruptRepositoryChat(conversationId: string): Promise<'interrupt_requested'> {
      const result = await invokeData<{ status: 'interrupt_requested' }>(
        invokeCommand,
        'interrupt_repository_chat',
        { conversationId },
      );
      return result.status;
    },
    async openWorktreeConversation(input: {
      environmentId: string;
      modelId: string;
    }): Promise<RepositoryConversation> {
      return invokeData<RepositoryConversation>(invokeCommand, 'open_worktree_conversation', {
        input,
      });
    },
    async listWorktreeConversationMessages(
      conversationId: string,
    ): Promise<FreeConversationMessage[]> {
      return invokeData<FreeConversationMessage[]>(
        invokeCommand,
        'list_worktree_conversation_messages',
        { conversationId },
      );
    },
    async sendWorktreeChatMessage(
      input: { conversationId: string; content: string },
      onEvent: (event: FreeChatStreamEvent) => void,
    ): Promise<FreeChatTurn> {
      const eventChannel = createFreeChatChannel();
      eventChannel.onmessage = onEvent;
      return invokeData<FreeChatTurn>(invokeCommand, 'send_worktree_chat_message', {
        input,
        onEvent: eventChannel,
      });
    },
    async interruptWorktreeChat(conversationId: string): Promise<'interrupt_requested'> {
      const result = await invokeData<{ status: 'interrupt_requested' }>(
        invokeCommand,
        'interrupt_worktree_chat',
        { conversationId },
      );
      return result.status;
    },
    async getCodeRepository(projectId: string): Promise<CodeRepository | undefined> {
      return invokeData<CodeRepository | undefined>(invokeCommand, 'get_code_repository', {
        projectId,
      });
    },
    async getCodeEnvironment(initiativeId: string): Promise<CodeEnvironment | undefined> {
      return invokeData<CodeEnvironment | undefined>(invokeCommand, 'get_code_environment', {
        initiativeId,
      });
    },
    async previewWorktreeCreation(initiativeId: string): Promise<WorktreePreview> {
      return invokeData<WorktreePreview>(invokeCommand, 'preview_worktree_creation', {
        initiativeId,
      });
    },
    async previewWorktreeRemoval(initiativeId: string): Promise<WorktreePreview> {
      return invokeData<WorktreePreview>(invokeCommand, 'preview_worktree_removal', {
        initiativeId,
      });
    },
    async confirmWorktreePreview(input: {
      previewId: string;
      initiativeId: string;
    }): Promise<CodeEnvironment | undefined> {
      return invokeData<CodeEnvironment | undefined>(invokeCommand, 'confirm_worktree_preview', {
        input,
      });
    },
    async runCodexAnalysis(initiativeId: string): Promise<CodexAnalysis> {
      return invokeData<CodexAnalysis>(invokeCommand, 'run_codex_analysis', {
        input: { initiativeId },
      });
    },
    async startCodexSession(initiativeId: string): Promise<CodexSession> {
      return invokeData<CodexSession>(invokeCommand, 'start_codex_session', {
        input: { initiativeId },
      });
    },
    async getCodexSession(initiativeId: string): Promise<CodexSession | undefined> {
      return invokeData<CodexSession | undefined>(invokeCommand, 'get_codex_session', {
        initiativeId,
      });
    },
    async cancelCodexSession(initiativeId: string): Promise<CodexSession> {
      return invokeData<CodexSession>(invokeCommand, 'cancel_codex_session', { initiativeId });
    },
    async createFreeConversation(input: {
      title: string;
      modelId: string;
    }): Promise<FreeConversation> {
      return invokeData<FreeConversation>(invokeCommand, 'create_free_conversation', {
        input,
      });
    },
    async listFreeConversations(): Promise<FreeConversation[]> {
      return invokeData<FreeConversation[]>(invokeCommand, 'list_free_conversations');
    },
    async getFreeConversation(id: string): Promise<FreeConversation | undefined> {
      return invokeData<FreeConversation | undefined>(invokeCommand, 'get_free_conversation', {
        id,
      });
    },
    async renameFreeConversation(input: { id: string; title: string }): Promise<FreeConversation> {
      return invokeData<FreeConversation>(invokeCommand, 'rename_free_conversation', { input });
    },
    async updateFreeConversationModel(input: {
      id: string;
      modelId: string;
    }): Promise<FreeConversation> {
      return invokeData<FreeConversation>(invokeCommand, 'update_free_conversation_model', {
        input,
      });
    },
    async previewDeleteFreeConversation(id: string): Promise<DeleteFreeConversationPreview> {
      return invokeData<DeleteFreeConversationPreview>(
        invokeCommand,
        'preview_delete_free_conversation',
        { id },
      );
    },
    async deleteFreeConversation(id: string): Promise<{ id: string }> {
      return invokeData<{ id: string }>(invokeCommand, 'delete_free_conversation', {
        input: { id, confirmed: true },
      });
    },
    async appendFreeConversationMessage(input: {
      conversationId: string;
      author: FreeConversationMessage['author'];
      content: string;
    }): Promise<FreeConversationMessage> {
      return invokeData<FreeConversationMessage>(
        invokeCommand,
        'append_free_conversation_message',
        {
          input,
        },
      );
    },
    async listFreeConversationMessages(conversationId: string): Promise<FreeConversationMessage[]> {
      return invokeData<FreeConversationMessage[]>(
        invokeCommand,
        'list_free_conversation_messages',
        { conversationId },
      );
    },
    async startFreeChat(conversationId: string): Promise<'ready'> {
      const result = await invokeData<{ status: 'ready' }>(invokeCommand, 'start_free_chat', {
        conversationId,
      });
      return result.status;
    },
    async sendFreeChatMessage(
      input: {
        conversationId: string;
        content: string;
      },
      onEvent: (event: FreeChatStreamEvent) => void,
    ): Promise<FreeChatTurn> {
      const eventChannel = createFreeChatChannel();
      eventChannel.onmessage = onEvent;
      return invokeData<FreeChatTurn>(invokeCommand, 'send_free_chat_message', {
        input,
        onEvent: eventChannel,
      });
    },
    async interruptFreeChat(conversationId: string): Promise<'interrupt_requested'> {
      const result = await invokeData<{ status: 'interrupt_requested' }>(
        invokeCommand,
        'interrupt_free_chat',
        { conversationId },
      );
      return result.status;
    },
  };
}

export const orbitClient = createOrbitClient(invoke);

async function invokeData<TData>(
  invokeCommand: InvokeCommand,
  command: string,
  args?: Record<string, unknown>,
): Promise<TData> {
  try {
    const response = await invokeCommand<CommandResponse<TData>>(command, args);
    return response.data;
  } catch (error: unknown) {
    throw new OrbitClientError(toOrbitCommandError(error));
  }
}

function toOrbitCommandError(error: unknown): OrbitCommandError {
  if (isOrbitCommandError(error)) {
    return error;
  }

  return {
    code: 'UNAVAILABLE',
    message: 'Não foi possível comunicar com o núcleo do Orbit.',
    retryable: true,
  };
}

function isOrbitCommandError(error: unknown): error is OrbitCommandError {
  return (
    typeof error === 'object' &&
    error !== null &&
    'code' in error &&
    'message' in error &&
    'retryable' in error &&
    typeof error.code === 'string' &&
    typeof error.message === 'string' &&
    typeof error.retryable === 'boolean'
  );
}
