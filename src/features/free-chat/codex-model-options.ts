import type { SelectOption } from '@/shared/ui/select/select';

export const defaultCodexModelId = 'gpt-5.6-sol';

// The initial catalog mirrors the locally detected Codex CLI. Runtime-provided
// catalogs will replace this presentation list when additional runtimes arrive.
export const codexModelOptions: readonly SelectOption[] = [
  { value: 'gpt-5.6-sol', label: 'GPT-5.6 Sol' },
  { value: 'gpt-5.6-terra', label: 'GPT-5.6 Terra' },
  { value: 'gpt-5.6-luna', label: 'GPT-5.6 Luna' },
  { value: 'gpt-5.5', label: 'GPT-5.5' },
  { value: 'gpt-5.2', label: 'GPT-5.2' },
];
