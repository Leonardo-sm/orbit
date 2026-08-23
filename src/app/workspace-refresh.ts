import { useSyncExternalStore } from 'react';

let version = 0;
const listeners = new Set<() => void>();

export function refreshWorkspace(): void {
  version += 1;
  listeners.forEach((listener) => listener());
}

export function useWorkspaceVersion(): number {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => version,
    () => version,
  );
}
