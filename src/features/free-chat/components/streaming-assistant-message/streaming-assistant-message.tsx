import { Brain, LoaderCircle } from 'lucide-react';
import { useTranslation } from 'react-i18next';

import type { FreeChatStreamState } from '../../hooks/use-free-chat';
import { MarkdownMessage } from '../markdown-message/markdown-message';
import {
  assistantMessage,
  reasoningBody,
  reasoningPanel,
  reasoningSummary,
  streamingAnswer,
  streamingCursor,
} from '../../free-chat.styles';

export function StreamingAssistantMessage({ stream }: { stream: FreeChatStreamState }) {
  const { t } = useTranslation();
  const isActive = !['failed', 'interrupted'].includes(stream.phase);

  return (
    <li className={assistantMessage} data-testid="streaming-assistant-message">
      <span aria-hidden="true" className="mt-2 size-2 shrink-0 rounded-full bg-orbit-accent" />
      <div className="min-w-0 flex-1">
        {stream.reasoning || stream.phase === 'reasoning' || stream.phase === 'starting' ? (
          <details className={reasoningPanel} open={isActive && !stream.answer}>
            <summary className={reasoningSummary}>
              {stream.phase === 'starting' ? (
                <LoaderCircle aria-hidden="true" className="size-3.5 animate-spin" />
              ) : (
                <Brain aria-hidden="true" className="size-3.5" />
              )}
              {t(stream.reasoning ? 'chat.reasoning' : 'chat.thinking')}
            </summary>
            {stream.reasoning ? <p className={reasoningBody}>{stream.reasoning}</p> : null}
          </details>
        ) : null}

        {stream.answer ? (
          <div aria-live="off" className={streamingAnswer}>
            <MarkdownMessage content={stream.answer} />
            {isActive ? <span aria-hidden="true" className={streamingCursor} /> : null}
          </div>
        ) : stream.phase === 'answering' ? null : (
          <div aria-hidden="true" className="mt-3 flex items-center gap-1.5">
            {[0, 1, 2].map((index) => (
              <span
                className="size-1.5 animate-pulse rounded-full bg-orbit-workspace-muted"
                key={index}
                style={{ animationDelay: `${index * 120}ms` }}
              />
            ))}
          </div>
        )}
      </div>
    </li>
  );
}
