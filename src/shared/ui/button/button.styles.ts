export const buttonBase =
  'inline-flex items-center justify-center rounded-orbit-sm font-semibold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus disabled:pointer-events-none disabled:opacity-60';

export const buttonVariants = {
  primary: 'bg-orbit-accent text-orbit-sidebar hover:brightness-95',
  secondary:
    'border border-orbit-workspace-border bg-orbit-workspace-raised text-orbit-workspace-text hover:bg-orbit-workspace',
  ghost:
    'text-orbit-workspace-muted hover:bg-orbit-workspace-raised hover:text-orbit-workspace-text',
  danger: 'bg-orbit-danger text-white hover:brightness-95',
};

export const buttonSizes = { sm: 'px-3 py-1.5 text-xs', md: 'px-3 py-2 text-sm' };
