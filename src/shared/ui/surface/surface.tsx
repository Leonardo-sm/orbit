import type { ComponentProps } from 'react';

import { cn } from '../../lib/cn';
import { surfaceBase } from './surface.styles';

export function Surface({ className, ...props }: ComponentProps<'div'>) {
  return <div className={cn(surfaceBase, className)} {...props} />;
}
