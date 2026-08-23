import { useEffect, useState } from 'react';

import type { CodexSession } from '../../app/orbit-client';

export type CodexSessionClient = {
  cancelCodexSession(initiativeId: string): Promise<CodexSession>;
  getCodexSession(initiativeId: string): Promise<CodexSession | undefined>;
  startCodexSession(initiativeId: string): Promise<CodexSession>;
};

export function CodexSessionPanel({
  client,
  initiativeId,
}: {
  client: CodexSessionClient;
  initiativeId: string;
}) {
  const [session, setSession] = useState<CodexSession>();
  const [isStarting, setIsStarting] = useState(false);
  const [isCancelling, setIsCancelling] = useState(false);
  const [message, setMessage] = useState<string>();

  useEffect(() => {
    void client
      .getCodexSession(initiativeId)
      .then(setSession)
      .catch(() => setMessage('Não foi possível consultar a sessão Codex.'));
  }, [client, initiativeId]);

  async function start() {
    setIsStarting(true);
    try {
      setSession(await client.startCodexSession(initiativeId));
      setMessage('Sessão Codex iniciada para esta worktree.');
    } catch {
      setMessage('Não foi possível iniciar a sessão Codex. Verifique o ambiente de código.');
    } finally {
      setIsStarting(false);
    }
  }

  async function cancel() {
    setIsCancelling(true);
    try {
      setSession(await client.cancelCodexSession(initiativeId));
      setMessage('Sessão Codex interrompida com segurança.');
    } catch {
      setMessage('Não foi possível interromper a sessão Codex.');
    } finally {
      setIsCancelling(false);
    }
  }

  const isActive = session?.status === 'active';
  return (
    <section
      aria-labelledby="codex-session-title"
      className="mt-4 rounded-orbit-md border border-orbit-workspace-border p-3"
    >
      <h3 id="codex-session-title" className="text-sm font-semibold text-orbit-workspace-text">
        Sessão Codex
      </h3>
      <p className="mt-1 text-xs text-orbit-workspace-muted">{sessionMessage(session?.status)}</p>
      {isActive ? (
        <button
          className="mt-2"
          disabled={isCancelling}
          type="button"
          onClick={() => void cancel()}
        >
          {isCancelling ? 'Interrompendo…' : 'Interromper sessão'}
        </button>
      ) : (
        <button className="mt-2" disabled={isStarting} type="button" onClick={() => void start()}>
          {isStarting ? 'Iniciando…' : 'Iniciar sessão Codex'}
        </button>
      )}
      {message ? (
        <p role="status" className="mt-2 text-xs text-orbit-workspace-muted">
          {message}
        </p>
      ) : null}
    </section>
  );
}

function sessionMessage(status: CodexSession['status'] | undefined): string {
  switch (status) {
    case 'active':
      return 'Ativa. Eventos e aprovações aparecerão aqui.';
    case 'interrupted':
      return 'Interrompida. Pode ser retomada em uma etapa posterior.';
    case 'recovery_required':
      return 'Precisa de recuperação antes de continuar.';
    case 'completed':
      return 'Concluída.';
    case 'failed':
      return 'Falhou. Consulte o diagnóstico seguro da sessão.';
    default:
      return 'Nenhuma sessão ativa para esta iniciativa.';
  }
}
