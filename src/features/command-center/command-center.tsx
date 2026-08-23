import { useState } from 'react';

import type { Project } from '../../app/orbit-client';
import { Button } from '../../shared/ui/button/button';
import { InlineAlert } from '../../shared/ui/inline-alert/inline-alert';
import { Input } from '../../shared/ui/input/input';
import { Surface } from '../../shared/ui/surface/surface';

import { useCreateProject, useProjects } from './hooks/use-projects';

export type CommandCenterClient = {
  createProject(input: { name: string }): Promise<Project>;
  listProjects(): Promise<Project[]>;
};

type CommandCenterProps = {
  client: CommandCenterClient;
  onProjectCreated?: () => void;
};

/** Local workspace overview; all durable work is requested from the Rust core. */
export function CommandCenter({ client, onProjectCreated }: CommandCenterProps) {
  const [name, setName] = useState('');
  const [errorMessage, setErrorMessage] = useState<string>();
  const projectsQuery = useProjects(client);
  const createProject = useCreateProject(client);

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const trimmedName = name.trim();

    if (!trimmedName) {
      return;
    }

    try {
      await createProject.mutateAsync({ name: trimmedName });
      onProjectCreated?.();
      setName('');
      setErrorMessage(undefined);
    } catch {
      setErrorMessage('Não foi possível criar o projeto. Revise os dados e tente novamente.');
    }
  }

  if (projectsQuery.isPending) {
    return <p className="text-sm text-orbit-workspace-muted">Carregando projetos locais…</p>;
  }

  if (projectsQuery.isError) {
    return (
      <InlineAlert className="text-sm">Não foi possível carregar os projetos locais.</InlineAlert>
    );
  }
  const projects = projectsQuery.data;

  return (
    <section aria-labelledby="projects-title" className="mt-12">
      <div className="flex items-center justify-between gap-4">
        <h2 id="projects-title" className="text-sm font-semibold text-orbit-workspace-text">
          Projetos locais
        </h2>
        <span className="text-xs text-orbit-workspace-muted">{projects.length} ativos</span>
      </div>

      <form className="mt-4 flex gap-2" onSubmit={(event) => void handleSubmit(event)}>
        <label className="sr-only" htmlFor="project-name">
          Nome do projeto
        </label>
        <Input
          className="flex-1"
          id="project-name"
          onChange={(event) => setName(event.target.value)}
          placeholder="Novo projeto"
          value={name}
        />
        <Button size="sm" type="submit">
          Criar projeto
        </Button>
      </form>

      {errorMessage ? <InlineAlert>{errorMessage}</InlineAlert> : null}

      {projects.length === 0 ? (
        <p className="mt-5 text-sm text-orbit-workspace-muted">
          Crie um projeto para organizar iniciativas, tarefas e contexto.
        </p>
      ) : (
        <ul className="mt-5 grid gap-3 lg:grid-cols-3">
          {projects.map((project) => (
            <li key={project.id}>
              <Surface className="p-4">
                <p className="text-xs text-orbit-workspace-muted">Projeto</p>
                <h3 className="mt-3 text-sm font-semibold text-orbit-workspace-text">
                  {project.name}
                </h3>
              </Surface>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
