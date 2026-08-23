import type { ComponentProps } from 'react';

import { cn } from '../../lib/cn';
import { textareaBase } from './textarea.styles';

export function Textarea({ className, ...props }: ComponentProps<'textarea'>) {
  return <textarea className={cn(textareaBase, className)} {...props} />;
}
