import * as SelectPrimitive from '@radix-ui/react-select';
import { Check, ChevronDown } from 'lucide-react';

import { cn } from '../../lib/cn';
import { selectContent, selectItem, selectTrigger } from './select.styles';

export type SelectOption = { label: string; value: string };

export function Select({
  'aria-label': ariaLabel,
  className,
  disabled = false,
  id,
  onValueChange,
  options,
  placeholder,
  value,
}: {
  'aria-label': string;
  className?: string;
  disabled?: boolean;
  id?: string;
  onValueChange: (value: string) => void;
  options: readonly SelectOption[];
  placeholder?: string;
  value?: string | undefined;
}) {
  const rootValue = value === undefined ? {} : { value };

  return (
    <SelectPrimitive.Root disabled={disabled} onValueChange={onValueChange} {...rootValue}>
      <SelectPrimitive.Trigger
        aria-label={ariaLabel}
        className={cn(selectTrigger, className)}
        id={id}
      >
        <SelectPrimitive.Value placeholder={placeholder} />
        <SelectPrimitive.Icon aria-hidden="true" className="text-orbit-workspace-muted">
          <ChevronDown className="size-4" />
        </SelectPrimitive.Icon>
      </SelectPrimitive.Trigger>
      <SelectPrimitive.Portal>
        <SelectPrimitive.Content className={selectContent}>
          <SelectPrimitive.Viewport className="p-1">
            {options.map((option) => (
              <SelectPrimitive.Item className={selectItem} key={option.value} value={option.value}>
                <SelectPrimitive.ItemIndicator className="absolute left-2">
                  <Check aria-hidden="true" className="size-3.5" />
                </SelectPrimitive.ItemIndicator>
                <SelectPrimitive.ItemText>{option.label}</SelectPrimitive.ItemText>
              </SelectPrimitive.Item>
            ))}
          </SelectPrimitive.Viewport>
        </SelectPrimitive.Content>
      </SelectPrimitive.Portal>
    </SelectPrimitive.Root>
  );
}
