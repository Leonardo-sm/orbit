import { Maximize2, Minus, Orbit, Square, X } from 'lucide-react';
import type { MouseEvent, ReactNode } from 'react';

import { cn } from '@/shared/lib/cn';

import type { DesktopPlatform } from './desktop-platform';
import { detectDesktopPlatform } from './desktop-platform';
import {
  closeCurrentWindow,
  minimizeCurrentWindow,
  startCurrentWindowDragging,
  toggleCurrentWindowMaximize,
} from './window-titlebar-client';
import {
  macControlButton,
  macControlIcon,
  macControls,
  titlebar,
  titlebarBrand,
  titlebarBrandMark,
  titlebarCenter,
  titlebarSide,
  windowControls,
  windowsCloseButton,
  windowsControlButton,
} from './window-titlebar.styles';

type WindowTitlebarLabels = {
  close: string;
  controls: string;
  maximize: string;
  minimize: string;
  productName: string;
  titlebar: string;
};

type WindowTitlebarProps = {
  centerContent?: ReactNode;
  labels: WindowTitlebarLabels;
  platform?: DesktopPlatform;
};

function runWindowAction(action: () => Promise<void>) {
  void action().catch(() => undefined);
}

function MacWindowControls({ labels }: { labels: WindowTitlebarLabels }) {
  return (
    <div aria-label={labels.controls} className={macControls} role="group">
      <button
        aria-label={labels.close}
        className={cn(macControlButton, 'bg-[var(--orbit-color-macos-close)]')}
        onClick={() => runWindowAction(closeCurrentWindow)}
        title={labels.close}
        type="button"
      >
        <X aria-hidden="true" className={macControlIcon} strokeWidth={2.5} />
      </button>
      <button
        aria-label={labels.minimize}
        className={cn(macControlButton, 'bg-[var(--orbit-color-macos-minimize)]')}
        onClick={() => runWindowAction(minimizeCurrentWindow)}
        title={labels.minimize}
        type="button"
      >
        <Minus aria-hidden="true" className={macControlIcon} strokeWidth={2.5} />
      </button>
      <button
        aria-label={labels.maximize}
        className={cn(macControlButton, 'bg-[var(--orbit-color-macos-maximize)]')}
        onClick={() => runWindowAction(toggleCurrentWindowMaximize)}
        title={labels.maximize}
        type="button"
      >
        <Maximize2 aria-hidden="true" className={macControlIcon} strokeWidth={2.5} />
      </button>
    </div>
  );
}

function WindowsWindowControls({ labels }: { labels: WindowTitlebarLabels }) {
  return (
    <div aria-label={labels.controls} className={windowControls} role="group">
      <button
        aria-label={labels.minimize}
        className={windowsControlButton}
        onClick={() => runWindowAction(minimizeCurrentWindow)}
        title={labels.minimize}
        type="button"
      >
        <Minus aria-hidden="true" className="size-3.5" strokeWidth={1.6} />
      </button>
      <button
        aria-label={labels.maximize}
        className={windowsControlButton}
        onClick={() => runWindowAction(toggleCurrentWindowMaximize)}
        title={labels.maximize}
        type="button"
      >
        <Square aria-hidden="true" className="size-3" strokeWidth={1.5} />
      </button>
      <button
        aria-label={labels.close}
        className={cn(windowsControlButton, windowsCloseButton)}
        onClick={() => runWindowAction(closeCurrentWindow)}
        title={labels.close}
        type="button"
      >
        <X aria-hidden="true" className="size-4" strokeWidth={1.5} />
      </button>
    </div>
  );
}

export function WindowTitlebar({
  centerContent,
  labels,
  platform = detectDesktopPlatform(),
}: WindowTitlebarProps) {
  function handleMouseDown(event: MouseEvent<HTMLElement>) {
    const target = event.target as Element;
    const isInteractive = target.closest('button, a, input, select, textarea, [role="button"]');

    if (event.button !== 0 || isInteractive) return;

    runWindowAction(event.detail === 2 ? toggleCurrentWindowMaximize : startCurrentWindowDragging);
  }

  const brand = (
    <div className={titlebarBrand}>
      <span aria-hidden="true" className={titlebarBrandMark}>
        <Orbit className="size-3.5" />
      </span>
      <span className="truncate">{labels.productName}</span>
    </div>
  );

  return (
    <header aria-label={labels.titlebar} className={titlebar} onMouseDown={handleMouseDown}>
      <div className={titlebarSide}>
        {platform === 'macos' ? <MacWindowControls labels={labels} /> : brand}
        {platform === 'macos' ? brand : null}
      </div>
      <div className={titlebarCenter}>{centerContent}</div>
      <div className={cn(titlebarSide, 'col-start-3 justify-end')}>
        {platform === 'windows' ? <WindowsWindowControls labels={labels} /> : null}
      </div>
    </header>
  );
}
