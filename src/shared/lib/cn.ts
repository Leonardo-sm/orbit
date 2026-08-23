import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

/** Merges conditional classes while keeping the final Tailwind utility deterministic. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
