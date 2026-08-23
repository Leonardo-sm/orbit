import type { ComponentProps } from 'react';

import { cn } from '../../lib/cn';
import { inputBase } from './input.styles';

export function Input({ className, ...props }: ComponentProps<'input'>) {
  return <input className={cn(inputBase, className)} {...props} />;
}
