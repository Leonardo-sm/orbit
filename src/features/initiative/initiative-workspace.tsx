import { useEffect, useState } from 'react';

import type {
  Artifact,
  Brief,
  Decision,
  Initiative,
  Project,
  TimelineEntry,
} from '../../app/orbit-client';
import { refreshWorkspace, useWorkspaceVersion } from '../../app/workspace-refresh';
import { TaskBoard, type TaskBoardClient } from '../tasks/task-board';

export type InitiativeWorkspaceClient = TaskBoardClient & {
  getBrief(initiativeId: string): Promise<Brief | undefined>;
  listArtifacts(initiativeId: string): Promise<Artifact[]>;
  listDecisions(initiativeId: string): Promise<Decision[]>;
  listInitiatives(projectId: string): Promise<Initiative[]>;
  listProjects(): Promise<Project[]>;
  listTimeline(initiativeId: string): Promise<TimelineEntry[]>;
  recordArtifact(input: {
    initiativeId: string;
    title: string;
    content: string;
  }): Promise<Artifact>;
  recordDecision(input: {
    initiativeId: string;
    summary: string;
    rationale: string;
  }): Promise<Decision>;
  saveBrief(input: Omit<Brief, 'updatedAtEpochMillis'>): Promise<Brief>;
};

export function InitiativeWorkspace({ client }: { client: InitiativeWorkspaceClient }) {
  const workspaceVersion = useWorkspaceVersion();
  const [initiatives, setInitiatives] = useState<Initiative[]>([]);
  const [selectedId, setSelectedId] = useState<string>();
  const [brief, setBrief] = useState<Brief>();
  const [decisions, setDecisions] = useState<Decision[]>([]);
  const [artifacts, setArtifacts] = useState<Artifact[]>([]);
  const [timeline, setTimeline] = useState<TimelineEntry[]>([]);
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [errorMessage, setErrorMessage] = useState<string>();

  useEffect(() => {
    let active = true;
    void client
      .listProjects()
      .then(async (projects) => {
        const results = await Promise.all(
          projects.map((project) => client.listInitiatives(project.id)),
        );
        if (active) {
          const all = results.flat();
          setInitiatives(all);
          setSelectedId(all[0]?.id);
          setStatus('ready');
        }
      })
      .catch(() => {
        if (active) {
          setStatus('error');
          setErrorMessage('Não foi possível carregar as iniciativas.');
        }
      });
    return () => {
      active = false;
    };
  }, [client, workspaceVersion]);
  useEffect(() => {
    let active = true;
    if (!selectedId) return undefined;
    void Promise.all([
      client.getBrief(selectedId),
      client.listDecisions(selectedId),
      client.listArtifacts(selectedId),
      client.listTimeline(selectedId),
    ])
      .then(([nextBrief, nextDecisions, nextArtifacts, nextTimeline]) => {
        if (active) {
          setBrief(nextBrief);
          setDecisions(nextDecisions);
          setArtifacts(nextArtifacts);
          setTimeline(nextTimeline);
        }
      })
      .catch(() => {
        if (active) setErrorMessage('Não foi possível carregar o contexto da iniciativa.');
      });
    return () => {
      active = false;
    };
  }, [client, selectedId]);

  async function saveBrief(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedId) return;
    const form = new FormData(event.currentTarget);
    try {
      const saved = await client.saveBrief({
        initiativeId: selectedId,
        scope: readText(form, 'scope'),
        outOfScope: readText(form, 'outOfScope'),
        acceptanceCriteria: readText(form, 'acceptanceCriteria'),
        risks: readText(form, 'risks'),
      });
      setBrief(saved);
      refreshWorkspace();
    } catch {
      setErrorMessage('Não foi possível salvar o brief.');
    }
  }
  async function addDecision(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedId) return;
    const form = new FormData(event.currentTarget);
    try {
      const decision = await client.recordDecision({
        initiativeId: selectedId,
        summary: readText(form, 'summary'),
        rationale: readText(form, 'rationale'),
      });
      setDecisions((current) => [decision, ...current]);
      refreshWorkspace();
      event.currentTarget.reset();
    } catch {
      setErrorMessage('Não foi possível registrar a decisão.');
    }
  }

  async function addArtifact(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedId) return;
    const form = new FormData(event.currentTarget);
    try {
      const artifact = await client.recordArtifact({
        initiativeId: selectedId,
        title: readText(form, 'artifactTitle'),
        content: readText(form, 'artifactContent'),
      });
      setArtifacts((current) => [artifact, ...current]);
      refreshWorkspace();
      event.currentTarget.reset();
    } catch {
      setErrorMessage('Não foi possível registrar o artefato.');
    }
  }

  if (status === 'loading')
    return <p className="text-sm text-orbit-workspace-muted">Carregando iniciativas…</p>;
  if (status === 'error')
    return (
      <p role="alert" className="text-sm text-orbit-danger">
        {errorMessage}
      </p>
    );
  if (!selectedId)
    return (
      <p className="text-sm text-orbit-workspace-muted">
        Crie uma iniciativa para registrar seu contexto.
      </p>
    );
  const selected = initiatives.find((initiative) => initiative.id === selectedId);
  return (
    <section aria-labelledby="initiative-title" className="mt-12">
      <h2 id="initiative-title" className="text-sm font-semibold text-orbit-workspace-text">
        Iniciativa
      </h2>
      <select
        aria-label="Iniciativa ativa"
        className="mt-3 w-full rounded-orbit-sm border border-orbit-workspace-border bg-orbit-workspace-raised px-3 py-2 text-sm text-orbit-workspace-text"
        onChange={(event) => setSelectedId(event.target.value)}
        value={selectedId}
      >
        {initiatives.map((initiative) => (
          <option key={initiative.id} value={initiative.id}>
            {initiative.title}
          </option>
        ))}
      </select>
      <p className="mt-2 text-sm text-orbit-workspace-muted">{selected?.objective}</p>
      <form className="mt-5 grid gap-2" onSubmit={(event) => void saveBrief(event)}>
        <label className="text-xs text-orbit-workspace-muted" htmlFor="brief-scope">
          Escopo
        </label>
        <textarea
          className="rounded-orbit-sm border border-orbit-workspace-border bg-orbit-workspace-raised p-2 text-sm text-orbit-workspace-text"
          defaultValue={brief?.scope}
          id="brief-scope"
          name="scope"
        />
        <label className="sr-only" htmlFor="brief-out">
          Fora de escopo
        </label>
        <input
          defaultValue={brief?.outOfScope}
          id="brief-out"
          name="outOfScope"
          placeholder="Fora de escopo"
        />
        <label className="sr-only" htmlFor="brief-acceptance">
          Critérios de aceite
        </label>
        <input
          defaultValue={brief?.acceptanceCriteria}
          id="brief-acceptance"
          name="acceptanceCriteria"
          placeholder="Critérios de aceite"
        />
        <label className="sr-only" htmlFor="brief-risks">
          Riscos
        </label>
        <input defaultValue={brief?.risks} id="brief-risks" name="risks" placeholder="Riscos" />
        <button
          className="justify-self-start rounded-orbit-sm bg-orbit-accent px-3 py-2 text-xs font-semibold text-orbit-sidebar"
          type="submit"
        >
          Salvar brief
        </button>
      </form>
      <TaskBoard client={client} initiativeId={selectedId} />
      <section className="mt-8">
        <h3 className="text-sm font-semibold text-orbit-workspace-text">Decisões</h3>
        <form className="mt-3 flex gap-2" onSubmit={(event) => void addDecision(event)}>
          <input aria-label="Decisão" name="summary" placeholder="Decisão tomada" />
          <input aria-label="Racional" name="rationale" placeholder="Por quê" />
          <button type="submit">Registrar</button>
        </form>
        <ul>
          {decisions.map((decision) => (
            <li key={decision.id}>{decision.summary}</li>
          ))}
        </ul>
      </section>
      <section className="mt-8">
        <h3 className="text-sm font-semibold text-orbit-workspace-text">Artefatos</h3>
        <form className="mt-3 flex gap-2" onSubmit={(event) => void addArtifact(event)}>
          <input
            aria-label="Título do artefato"
            name="artifactTitle"
            placeholder="Título do artefato"
          />
          <input
            aria-label="Conteúdo do artefato"
            name="artifactContent"
            placeholder="Conteúdo ou resumo"
          />
          <button type="submit">Adicionar</button>
        </form>
        <ul>
          {artifacts.map((artifact) => (
            <li key={artifact.id}>{artifact.title}</li>
          ))}
        </ul>
      </section>
      <section className="mt-8">
        <h3 className="text-sm font-semibold text-orbit-workspace-text">Timeline</h3>
        <ul>
          {timeline.map((entry) => (
            <li key={entry.id}>{entry.action}</li>
          ))}
        </ul>
      </section>
      {errorMessage ? (
        <p role="alert" className="mt-3 text-xs text-orbit-danger">
          {errorMessage}
        </p>
      ) : null}
    </section>
  );
}

function readText(form: FormData, name: string): string {
  const value = form.get(name);
  return typeof value === 'string' ? value : '';
}
