import * as Dialog from '@radix-ui/react-dialog';

import { Button } from '../button/button';
import { confirmationContent, confirmationOverlay } from './confirmation-dialog.styles';

export function ConfirmationDialog({
  cancelLabel = 'Cancelar',
  confirmLabel = 'Confirmar',
  description,
  onConfirm,
  open,
  title,
  onOpenChange,
}: {
  cancelLabel?: string;
  confirmLabel?: string;
  description: string;
  onConfirm: () => void;
  onOpenChange: (open: boolean) => void;
  open: boolean;
  title: string;
}) {
  return (
    <Dialog.Root onOpenChange={onOpenChange} open={open}>
      <Dialog.Portal>
        <Dialog.Overlay className={confirmationOverlay} />
        <Dialog.Content className={confirmationContent}>
          <Dialog.Title className="text-sm font-semibold text-orbit-workspace-text">
            {title}
          </Dialog.Title>
          <Dialog.Description className="mt-2 text-sm leading-6 text-orbit-workspace-muted">
            {description}
          </Dialog.Description>
          <div className="mt-5 flex justify-end gap-2">
            <Dialog.Close asChild>
              <Button variant="secondary">{cancelLabel}</Button>
            </Dialog.Close>
            <Button onClick={onConfirm}>{confirmLabel}</Button>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
