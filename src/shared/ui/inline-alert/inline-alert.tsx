import type { ComponentProps } from 'react';

import { cn } from '../../lib/cn';
import { inlineAlertBase, inlineAlertVariants } from './inline-alert.styles';

export function InlineAlert({
  children,
  className,
  variant = 'error',
  ...props
}: ComponentProps<'p'> & { variant?: 'error' | 'status' }) {
  return (
    <p
      className={cn(inlineAlertBase, inlineAlertVariants[variant], className)}
      role={variant === 'error' ? 'alert' : 'status'}
      {...props}
    >
      {children}
    </p>
  );
}
