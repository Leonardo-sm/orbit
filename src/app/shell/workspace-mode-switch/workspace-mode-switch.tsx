import { MessageCircle, SquareTerminal } from 'lucide-react';

import { cn } from '@/shared/lib/cn';

import {
  modeButton,
  modeButtonActive,
  modeButtonIdle,
  modeIndicator,
  modeSwitch,
} from './workspace-mode-switch.styles';

export type WorkspaceMode = 'chat' | 'code';

export function WorkspaceModeSwitch({
  ariaLabel,
  chatLabel,
  codeLabel,
  mode,
  onModeChange,
}: {
  ariaLabel: string;
  chatLabel: string;
  codeLabel: string;
  mode: WorkspaceMode;
  onModeChange: (mode: WorkspaceMode) => void;
}) {
  return (
    <div aria-label={ariaLabel} className={modeSwitch} role="group">
      <span
        aria-hidden="true"
        className={cn(modeIndicator, mode === 'code' && 'translate-x-full')}
      />
      <button
        aria-pressed={mode === 'chat'}
        className={cn(modeButton, mode === 'chat' ? modeButtonActive : modeButtonIdle)}
        onClick={() => onModeChange('chat')}
        type="button"
      >
        <MessageCircle aria-hidden="true" className="size-3.5" />
        {chatLabel}
      </button>
      <button
        aria-pressed={mode === 'code'}
        className={cn(modeButton, mode === 'code' ? modeButtonActive : modeButtonIdle)}
        onClick={() => onModeChange('code')}
        type="button"
      >
        <SquareTerminal aria-hidden="true" className="size-3.5" />
        {codeLabel}
      </button>
    </div>
  );
}
