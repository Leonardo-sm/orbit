import type { ComponentProps } from 'react';

import { cn } from '../../lib/cn';
import { buttonBase, buttonSizes, buttonVariants } from './button.styles';

type ButtonProps = ComponentProps<'button'> & {
  size?: 'sm' | 'md';
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
};

export function Button({
  className,
  size = 'md',
  type = 'button',
  variant = 'primary',
  ...props
}: ButtonProps) {
  return (
    <button
      className={cn(buttonBase, buttonVariants[variant], buttonSizes[size], className)}
      type={type}
      {...props}
    />
  );
}
