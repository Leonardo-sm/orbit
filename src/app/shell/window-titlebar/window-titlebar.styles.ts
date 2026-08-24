export const titlebar =
  'orbit-titlebar relative z-50 grid h-10 shrink-0 select-none grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center border-b border-orbit-sidebar-border bg-orbit-sidebar text-orbit-sidebar-text';
export const titlebarSide = 'flex h-full min-w-0 items-center';
export const titlebarBrand =
  'flex min-w-0 items-center gap-2.5 px-3 text-xs font-semibold tracking-[-0.01em]';
export const titlebarBrandMark =
  'grid size-6 shrink-0 place-items-center rounded-[0.45rem] bg-orbit-accent text-white shadow-[0_6px_18px_-9px_var(--orbit-color-accent)]';
export const titlebarCenter = 'absolute left-1/2 top-1/2 z-20 -translate-x-1/2 -translate-y-1/2';
export const windowControls = 'relative z-10 flex h-full items-center';
export const windowsControlButton =
  'grid h-full w-11 place-items-center text-orbit-sidebar-muted transition hover:bg-orbit-sidebar-hover hover:text-orbit-sidebar-text focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-orbit-focus';
export const windowsCloseButton =
  'hover:bg-orbit-danger hover:text-white focus-visible:outline-white';
export const macControls = 'group/controls relative z-10 flex items-center gap-2 px-3';
export const macControlButton =
  'group/control grid size-3.5 place-items-center rounded-full border border-black/15 text-black/70 shadow-inner focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus';
export const macControlIcon =
  'size-2.5 opacity-0 transition-opacity group-hover/controls:opacity-100 group-focus-within/controls:opacity-100';
