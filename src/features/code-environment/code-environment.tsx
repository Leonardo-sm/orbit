import { useEffect, useState } from 'react';

import { CodexSessionPanel, type CodexSessionClient } from '../codex-session/codex-session';

import type {
  CodeEnvironment,
  CodeRepository,
  CodexAnalysis,
  Initiative,
  Project,
  WorktreePreview,
} from '../../app/orbit-client';
import { Button } from '../../shared/ui/button/button';
import { ConfirmationDialog } from '../../shared/ui/confirmation-dialog/confirmation-dialog';
import { InlineAlert } from '../../shared/ui/inline-alert/inline-alert';
import { Input } from '../../shared/ui/input/input';
import { Select } from '../../shared/ui/select/select';
import { Surface } from '../../shared/ui/surface/surface';
import { cn } from '../../shared/lib/cn';

export type CodeEnvironmentClient = CodexSessionClient & {
  connectCodeRepository(input: {
    projectId: string;
    repositoryPath: string;
  }): Promise<CodeRepository>;
  confirmWorktreePreview(input: {
    previewId: string;
    initiativeId: string;
  }): Promise<CodeEnvironment | undefined>;
  getCodeEnvironment(initiativeId: string): Promise<CodeEnvironment | undefined>;
  getCodeRepository(projectId: string): Promise<CodeRepository | undefined>;
  listInitiatives(projectId: string): Promise<Initiative[]>;
  listProjects(): Promise<Project[]>;
  previewWorktreeCreation(initiativeId: string): Promise<WorktreePreview>;
  previewWorktreeRemoval(initiativeId: string): Promise<WorktreePreview>;
  runCodexAnalysis(initiativeId: string): Promise<CodexAnalysis>;
};

export function CodeEnvironmentWorkspace({
  client,
  variant = 'standalone',
}: {
  client: CodeEnvironmentClient;
  variant?: 'panel' | 'standalone';
}) {
  const [projects, setProjects] = useState<Project[]>([]);
  const [projectId, setProjectId] = useState<string>();
  const [initiatives, setInitiatives] = useState<Initiative[]>([]);
  const [initiativeId, setInitiativeId] = useState<string>();
  const [repository, setRepository] = useState<CodeRepository>();
  const [environment, setEnvironment] = useState<CodeEnvironment>();
  const [preview, setPreview] = useState<WorktreePreview>();
  const [message, setMessage] = useState<string>();
  const [analysis, setAnalysis] = useState<CodexAnalysis>();
  const [isAnalyzing, setIsAnalyzing] = useState(false);

  useEffect(() => {
    void client
      .listProjects()
      .then((items) => {
        setProjects(items);
        setProjectId(items[0]?.id);
      })
      .catch(() => setMessage('Não foi possível carregar projetos para o ambiente de código.'));
  }, [client]);
  useEffect(() => {
    if (!projectId) return;
    void Promise.all([client.listInitiatives(projectId), client.getCodeRepository(projectId)])
      .then(([items, connectedRepository]) => {
        setInitiatives(items);
        setInitiativeId(items[0]?.id);
        setRepository(connectedRepository);
      })
      .catch(() => setMessage('Não foi possível carregar o ambiente de código.'));
  }, [client, projectId]);
  useEffect(() => {
    if (!initiativeId) return;
    void client
      .getCodeEnvironment(initiativeId)
      .then(setEnvironment)
      .catch(() => setMessage('Não foi possível consultar a worktree.'));
  }, [client, initiativeId]);

  async function connect(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!projectId) return;
    const path = new FormData(event.currentTarget).get('repositoryPath');
    if (typeof path !== 'string' || !path.trim()) return;
    try {
      setRepository(await client.connectCodeRepository({ projectId, repositoryPath: path.trim() }));
      event.currentTarget.reset();
      setMessage('Repositório conectado.');
    } catch {
      setMessage('Não foi possível conectar este repositório Git.');
    }
  }
  async function requestPreview(action: 'create' | 'remove') {
    if (!initiativeId) return;
    try {
      setPreview(
        action === 'create'
          ? await client.previewWorktreeCreation(initiativeId)
          : await client.previewWorktreeRemoval(initiativeId),
      );
    } catch {
      setMessage('A operação foi bloqueada pelo estado atual do repositório.');
    }
  }
  async function confirm() {
    if (!preview || !initiativeId) return;
    try {
      const next = await client.confirmWorktreePreview({ previewId: preview.id, initiativeId });
      setEnvironment(next);
      setPreview(undefined);
      setMessage(
        next ? 'Worktree criada e vinculada à iniciativa.' : 'Worktree removida com segurança.',
      );
    } catch {
      setMessage('A prévia expirou ou o estado do repositório mudou.');
    }
  }
  async function analyze() {
    if (!initiativeId) return;
    setIsAnalyzing(true);
    try {
      setAnalysis(await client.runCodexAnalysis(initiativeId));
      setMessage('Análise Codex concluída.');
    } catch {
      setMessage('A análise Codex não pôde ser concluída. Verifique o runtime.');
    } finally {
      setIsAnalyzing(false);
    }
  }

  return (
    <section
      aria-labelledby="code-environment-title"
      className={cn(
        variant === 'standalone'
          ? 'mt-12 rounded-orbit-lg border border-orbit-workspace-border p-5'
          : 'min-w-0 p-4',
      )}
    >
      <h2 id="code-environment-title" className="text-sm font-semibold text-orbit-workspace-text">
        Código e ambiente
      </h2>
      {!projects.length ? (
        <p className="mt-3 text-sm text-orbit-workspace-muted">
          Crie um projeto antes de conectar um repositório.
        </p>
      ) : null}
      {projects.length ? (
        <Select
          aria-label="Projeto do ambiente"
          className="mt-3 w-full"
          value={projectId}
          onValueChange={setProjectId}
          options={projects.map((project) => ({ label: project.name, value: project.id }))}
        />
      ) : null}
      {!repository && projectId ? (
        <form
          className={cn('mt-3 flex gap-2', variant === 'panel' && 'flex-col')}
          onSubmit={(event) => void connect(event)}
        >
          <Input
            aria-label="Caminho do repositório"
            name="repositoryPath"
            placeholder="Caminho de um repositório Git local"
          />
          <Button size="sm" type="submit">
            Conectar Git
          </Button>
        </form>
      ) : null}
      {repository ? (
        <p className="mt-3 text-sm text-orbit-workspace-muted">
          {repository.name} · {repository.branch} ·{' '}
          {repository.state === 'clean' ? 'limpo' : 'com alterações'}
        </p>
      ) : null}
      {repository && initiatives.length ? (
        <>
          <Select
            aria-label="Iniciativa do ambiente"
            className="mt-3 w-full"
            value={initiativeId}
            onValueChange={setInitiativeId}
            options={initiatives.map((initiative) => ({
              label: initiative.title,
              value: initiative.id,
            }))}
          />
          {environment ? (
            <Surface className="mt-3 p-3 text-sm">
              <p>
                {environment.branch} ·{' '}
                {environment.state === 'clean' ? 'ambiente limpo' : 'alterações pendentes'}
              </p>
              <Button
                className="mt-2"
                disabled={isAnalyzing}
                size="sm"
                type="button"
                onClick={() => void analyze()}
              >
                {isAnalyzing ? 'Analisando com Codex…' : 'Analisar com Codex'}
              </Button>
              <Button
                className="mt-2"
                onClick={() => void requestPreview('remove')}
                size="sm"
                variant="secondary"
              >
                Preparar remoção
              </Button>
              {initiativeId ? (
                <CodexSessionPanel client={client} initiativeId={initiativeId} />
              ) : null}
            </Surface>
          ) : (
            <Button className="mt-3" onClick={() => void requestPreview('create')} size="sm">
              Preparar worktree
            </Button>
          )}
        </>
      ) : null}
      {preview ? (
        <ConfirmationDialog
          description={`Confirmar ${preview.action === 'create' ? 'criação' : 'remoção'} da branch ${preview.branch} em ${preview.repositoryName}? Esta ação só será executada pelo core após sua confirmação.`}
          onConfirm={() => void confirm()}
          onOpenChange={(open) => {
            if (!open) setPreview(undefined);
          }}
          open={Boolean(preview)}
          title="Confirmar mudança de worktree"
        />
      ) : null}
      {message ? <InlineAlert variant="status">{message}</InlineAlert> : null}
      {analysis ? (
        <p className="mt-2 text-xs text-orbit-workspace-muted">
          Execução {analysis.status}: {analysis.activities.join(', ') || 'sem atividades públicas'}.
        </p>
      ) : null}
    </section>
  );
}
