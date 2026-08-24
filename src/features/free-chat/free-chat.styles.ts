export const chatWorkspace = 'flex min-h-0 flex-1 overflow-hidden bg-orbit-workspace-raised';

export const historyPanel = 'flex h-full min-h-0 flex-col';

export const historyHeader = 'flex items-center justify-between gap-3 px-2';
export const historyLabel =
  'text-[0.65rem] font-semibold uppercase tracking-[0.16em] text-orbit-workspace-muted';
export const historyTitle = 'mt-0.5 text-sm font-semibold text-orbit-workspace-text';

export const newChatButton =
  'mt-5 flex w-full items-center justify-center gap-2 rounded-orbit-md bg-orbit-accent px-3 py-2.5 text-sm font-semibold text-white shadow-[0_10px_24px_-12px_var(--orbit-color-accent)] transition hover:-translate-y-0.5 hover:brightness-110 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus';

export const conversationList = 'mt-5 min-h-0 flex-1 space-y-1 overflow-y-auto';
export const conversationButton =
  'flex w-full items-start gap-2 rounded-orbit-md px-2.5 py-2 text-left text-xs transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus';
export const conversationButtonActive = 'bg-orbit-workspace-raised text-orbit-workspace-text';
export const conversationButtonIdle =
  'text-orbit-workspace-muted hover:bg-orbit-workspace-raised/70 hover:text-orbit-workspace-text';

export const emptyHistory =
  'mt-8 flex flex-col items-center gap-3 px-4 text-center text-xs leading-5 text-orbit-workspace-muted';
export const emptyHistoryIcon =
  'size-7 rounded-full border border-orbit-workspace-border bg-orbit-workspace-raised p-1.5 text-orbit-accent';

export const chatBody = 'relative flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden';

export const hero =
  'relative mx-auto flex w-full max-w-4xl flex-1 items-center justify-center overflow-hidden px-5 py-12 sm:px-10';
export const heroOrbitalGlow =
  'absolute left-1/2 top-[36%] size-[34rem] -translate-x-1/2 -translate-y-1/2 rounded-full border border-orbit-accent/15 bg-[radial-gradient(circle_at_center,var(--orbit-color-orbit-glow)_0,transparent_67%)] before:absolute before:inset-16 before:rounded-full before:border before:border-orbit-accent/10 after:absolute after:inset-32 after:rounded-full after:border after:border-orbit-accent/10';
export const heroEyebrow =
  'mx-auto flex w-fit items-center gap-2 rounded-full border border-orbit-workspace-border bg-orbit-workspace-raised/70 px-3 py-1.5 text-[0.68rem] font-semibold uppercase tracking-[0.14em] text-orbit-workspace-muted backdrop-blur';
export const heroTitle =
  'mx-auto mt-6 max-w-2xl text-center font-display text-4xl font-semibold leading-[1.02] tracking-[-0.05em] text-orbit-workspace-text sm:text-5xl';
export const heroDescription =
  'mx-auto mt-4 max-w-xl text-center text-sm leading-6 text-orbit-workspace-muted sm:text-[0.95rem]';

export const composer =
  'relative mx-auto mt-8 w-full max-w-2xl rounded-[1.1rem] border border-orbit-workspace-border bg-orbit-workspace-raised/90 p-3 shadow-[0_22px_65px_-35px_var(--orbit-color-accent)] backdrop-blur-xl transition focus-within:border-orbit-focus/70 focus-within:shadow-[0_24px_70px_-32px_var(--orbit-color-accent)]';
export const composerTextarea =
  'w-full resize-none border-0 bg-transparent px-1 py-1 text-[0.95rem] leading-6 text-orbit-workspace-text outline-none placeholder:text-orbit-workspace-muted/75 disabled:opacity-60';
export const composerFooter = 'mt-2 flex items-center justify-between gap-4';
export const composerHint = 'hidden text-[0.68rem] text-orbit-workspace-muted sm:block';
export const composerModelSelect = 'h-8 min-w-36 text-xs';
export const composerAction =
  'ml-auto grid size-9 shrink-0 place-items-center rounded-orbit-md bg-orbit-accent text-white shadow-sm transition hover:-translate-y-0.5 hover:brightness-110 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus disabled:translate-y-0 disabled:cursor-not-allowed disabled:opacity-35';

export const promptGrid = 'mx-auto mt-6 grid max-w-2xl gap-2 sm:grid-cols-3';
export const promptCard =
  'group flex items-start gap-3 rounded-orbit-lg border border-transparent bg-orbit-workspace-subtle/70 p-3 text-left transition hover:-translate-y-0.5 hover:border-orbit-workspace-border hover:bg-orbit-workspace-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orbit-focus';
export const promptIcon =
  'mt-0.5 size-4 shrink-0 text-orbit-accent transition group-hover:scale-110';
export const promptTitle = 'block text-xs font-semibold text-orbit-workspace-text';
export const promptDescription =
  'mt-1 hidden text-[0.68rem] leading-4 text-orbit-workspace-muted sm:block';

export const chatHeader =
  'flex min-h-20 items-center justify-between gap-4 border-b border-orbit-workspace-border px-4 sm:px-8';
export const chatHeaderCopy = 'min-w-0';
export const chatMode =
  'flex items-center gap-2 text-[0.65rem] font-semibold uppercase tracking-[0.14em] text-orbit-workspace-muted';
export const chatHeaderTitle =
  'mt-1 truncate font-display text-lg font-semibold tracking-[-0.025em] text-orbit-workspace-text';

export const messageList =
  'mx-auto flex min-h-0 w-full max-w-3xl flex-1 flex-col gap-7 overflow-y-auto px-4 py-8 sm:px-8';
export const userMessage =
  'max-w-[85%] self-end rounded-[1rem] rounded-br-sm bg-orbit-user-message px-4 py-3 text-sm leading-6 text-orbit-workspace-text';
export const assistantMessage =
  'flex max-w-[92%] items-start gap-3 self-start text-sm leading-7 text-orbit-workspace-text';
export const reasoningPanel =
  'mb-3 max-w-2xl rounded-orbit-md border border-orbit-workspace-border bg-orbit-workspace-subtle/70 px-3 py-2 text-orbit-workspace-muted';
export const reasoningSummary =
  'flex cursor-pointer list-none items-center gap-2 text-xs font-semibold [&::-webkit-details-marker]:hidden';
export const reasoningBody =
  'mt-2 whitespace-pre-wrap border-t border-orbit-workspace-border pt-2 text-xs leading-5';
export const streamingAnswer = 'whitespace-pre-wrap';
export const streamingCursor =
  'ml-1 inline-block h-4 w-0.5 translate-y-0.5 animate-pulse rounded-full bg-orbit-accent';

export const statusMessage =
  'absolute bottom-2 left-1/2 z-20 -translate-x-1/2 rounded-full border border-orbit-workspace-border bg-orbit-workspace-raised/95 px-3 py-1 text-[0.68rem] text-orbit-workspace-muted shadow-lg backdrop-blur';
