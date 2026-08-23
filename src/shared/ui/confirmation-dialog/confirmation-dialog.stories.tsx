import type { Meta, StoryObj } from '@storybook/react-vite';
import { useState } from 'react';

import { Button } from '../button/button';
import { ConfirmationDialog } from './confirmation-dialog';

const meta = { component: ConfirmationDialog, title: 'Shared/ConfirmationDialog' } satisfies Meta<
  typeof ConfirmationDialog
>;
export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {
  args: {
    description: 'A operação será executada pelo core local após a confirmação.',
    onConfirm: () => undefined,
    onOpenChange: () => undefined,
    open: false,
    title: 'Confirmar operação',
  },
  render: () => <DialogStory />,
};

function DialogStory() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button onClick={() => setOpen(true)}>Abrir confirmação</Button>
      <ConfirmationDialog
        description="A operação será executada pelo core local após a confirmação."
        onConfirm={() => setOpen(false)}
        onOpenChange={setOpen}
        open={open}
        title="Confirmar operação"
      />
    </>
  );
}
