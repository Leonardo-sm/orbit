import { useEffect, useState } from 'react';

import type { Initiative, Project } from '../../app/orbit-client';
import { refreshWorkspace, useWorkspaceVersion } from '../../app/workspace-refresh';
import { Button } from '../../shared/ui/button/button';
import { InlineAlert } from '../../shared/ui/inline-alert/inline-alert';
import { Input } from '../../shared/ui/input/input';
import { Select } from '../../shared/ui/select/select';
import { Textarea } from '../../shared/ui/textarea/textarea';

export type ProjectWorkspaceClient = {
  createInitiative(input: {
    projectId: string;
    title: string;
    objective: string;
  }): Promise<Initiative>;
  listInitiatives(projectId: string): Promise<Initiative[]>;
  listProjects(): Promise<Project[]>;
};

type ProjectWorkspaceProps = {
  client: ProjectWorkspaceClient;
};

/** Project-focused UI state. The Rust core owns all durable project and initiative rules. */
export function ProjectWorkspace({ client }: ProjectWorkspaceProps) {
  const workspaceVersion = useWorkspaceVersion();
  const [projects, setProjects] = useState<Project[]>([]);
  const [selectedProjectId, setSelectedProjectId] = useState<string>();
  const [initiatives, setInitiatives] = useState<Initiative[]>([]);
  const [title, setTitle] = useState('');
  const [objective, setObjective] = useState('');
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading');
  const [errorMessage, setErrorMessage] = useState<string>();

  useEffect(() => {
    let active = true;

    void client
      .listProjects()
      .then((result) => {
        if (active) {
          setProjects(result);
          setSelectedProjectId(result[0]?.id);
          setStatus('ready');
        }
      })
      .catch(() => {
        if (active) {
          setStatus('error');
          setErrorMessage('Não foi possível carregar os projetos locais.');
        }
      });

    return () => {
      active = false;
    };
  }, [client, workspaceVersion]);

  useEffect(() => {
    let active = true;

    if (!selectedProjectId) {
      return undefined;
    }

    void client
      .listInitiatives(selectedProjectId)
      .then((result) => {
        if (active) {
          setInitiatives(result);
        }
      })
      .catch(() => {
        if (active) {
          setErrorMessage('Não foi possível carregar as iniciativas.');
        }
      });

    return () => {
      active = false;
    };
  }, [client, selectedProjectId]);

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedProjectId || !title.trim() || !objective.trim()) {
      return;
    }

    try {
      const initiative = await client.createInitiative({
        projectId: selectedProjectId,
        title: title.trim(),
        objective: objective.trim(),
      });
      setInitiatives((current) => [initiative, ...current]);
      refreshWorkspace();
      setTitle('');
      setObjective('');
      setErrorMessage(undefined);
    } catch {
      setErrorMessage('Não foi possível criar a iniciativa. Revise os dados e tente novamente.');
    }
  }

  if (status === 'loading') {
    return <p className="text-sm text-orbit-workspace-muted">Carregando espaço do projeto…</p>;
  }

  if (status === 'error') {
    return <InlineAlert className="text-sm">{errorMessage}</InlineAlert>;
  }

  if (projects.length === 0) {
    return (
      <p className="text-sm text-orbit-workspace-muted">
        Crie um projeto antes de iniciar uma iniciativa.
      </p>
    );
  }

  return (
    <section aria-labelledby="project-workspace-title" className="mt-12">
      <h2 id="project-workspace-title" className="text-sm font-semibold text-orbit-workspace-text">
        Espaço do projeto
      </h2>

      <label className="mt-4 block text-xs text-orbit-workspace-muted" htmlFor="project-selector">
        Projeto ativo
      </label>
      <Select
        aria-label="Projeto ativo"
        className="mt-1"
        id="project-selector"
        onValueChange={setSelectedProjectId}
        options={projects.map((project) => ({ label: project.name, value: project.id }))}
        value={selectedProjectId}
      />

      <form className="mt-4 grid gap-2" onSubmit={(event) => void handleSubmit(event)}>
        <label className="sr-only" htmlFor="initiative-title">
          Título da iniciativa
        </label>
        <Input
          id="initiative-title"
          onChange={(event) => setTitle(event.target.value)}
          placeholder="Título da iniciativa"
          value={title}
        />
        <label className="sr-only" htmlFor="initiative-objective">
          Objetivo da iniciativa
        </label>
        <Textarea
          id="initiative-objective"
          onChange={(event) => setObjective(event.target.value)}
          placeholder="Objetivo que orienta este trabalho"
          value={objective}
        />
        <Button className="justify-self-start" size="sm" type="submit">
          Criar iniciativa
        </Button>
      </form>

      {errorMessage ? <InlineAlert>{errorMessage}</InlineAlert> : null}

      <ul className="mt-5 space-y-2">
        {initiatives.map((initiative) => (
          <li
            key={initiative.id}
            className="rounded-orbit-md border border-orbit-workspace-border bg-orbit-workspace-raised p-3"
          >
            <h3 className="text-sm font-semibold text-orbit-workspace-text">{initiative.title}</h3>
            <p className="mt-1 text-xs text-orbit-workspace-muted">{initiative.objective}</p>
          </li>
        ))}
      </ul>
    </section>
  );
}
