import { ArrowUp, CircleStop } from 'lucide-react';
import { useForm } from 'react-hook-form';
import type { Resolver } from 'react-hook-form';
import { useTranslation } from 'react-i18next';
import { z } from 'zod';

import { cn } from '@/shared/lib/cn';
import { Select } from '@/shared/ui/select/select';

import { codexModelOptions } from '../../codex-model-options';
import {
  composer,
  composerAction,
  composerFooter,
  composerHint,
  composerModelSelect,
  composerTextarea,
} from '../../free-chat.styles';

const composerSchema = z.object({ content: z.string().trim().min(1) });
type ComposerValues = z.infer<typeof composerSchema>;

const composerResolver: Resolver<ComposerValues> = (values) => {
  const result = composerSchema.safeParse(values);
  return result.success
    ? { values: result.data, errors: {} }
    : {
        values: {},
        errors: {
          content: {
            type: 'validate',
            message: result.error.issues[0]?.code ?? 'validation',
          },
        },
      };
};

type ChatComposerProps = {
  compact?: boolean;
  initialDraft?: string;
  isSending: boolean;
  modelId: string;
  onModelChange: (modelId: string) => void;
  onInterrupt: () => Promise<void>;
  onSend: (content: string) => Promise<void>;
};

export function ChatComposer({
  compact = false,
  initialDraft = '',
  isSending,
  modelId,
  onModelChange,
  onInterrupt,
  onSend,
}: ChatComposerProps) {
  const { t } = useTranslation();
  const {
    handleSubmit,
    register,
    reset,
    formState: { isValid },
  } = useForm<ComposerValues>({
    defaultValues: { content: initialDraft },
    mode: 'onChange',
    resolver: composerResolver,
  });
  const submit = async ({ content }: ComposerValues) => {
    await onSend(content);
    reset();
  };
  const field = register('content');
  return (
    <form
      className={cn(composer, compact && 'mt-0')}
      onSubmit={(event) => void handleSubmit(submit)(event)}
    >
      <label className="sr-only" htmlFor="free-chat-composer">
        {t('chat.messageLabel')}
      </label>
      <textarea
        {...field}
        className={composerTextarea}
        disabled={isSending}
        id="free-chat-composer"
        onKeyDown={(event) => {
          if (event.key === 'Enter' && !event.shiftKey) {
            event.preventDefault();
            event.currentTarget.form?.requestSubmit();
          }
        }}
        placeholder={t('chat.placeholder')}
        rows={compact ? 2 : 3}
      />
      <div className={composerFooter}>
        <div className="flex min-w-0 items-center gap-3">
          <span className={composerHint}>{t('chat.hint')}</span>
          <Select
            aria-label={t('chat.modelLabel')}
            className={composerModelSelect}
            disabled={isSending}
            onValueChange={onModelChange}
            options={codexModelOptions}
            value={modelId}
          />
        </div>
        {isSending ? (
          <button
            aria-label={t('chat.interrupt')}
            className={composerAction}
            onClick={() => void onInterrupt()}
            type="button"
          >
            <CircleStop aria-hidden="true" className="size-4" />
          </button>
        ) : (
          <button
            aria-label={t('chat.send')}
            className={composerAction}
            disabled={!isValid}
            type="submit"
          >
            <ArrowUp aria-hidden="true" className="size-4" />
          </button>
        )}
      </div>
    </form>
  );
}
