import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { StreamingAssistantMessage } from './streaming-assistant-message';

describe('StreamingAssistantMessage', () => {
  it('shows a reasoning summary and the partial answer', () => {
    render(
      <ol>
        <StreamingAssistantMessage
          stream={{
            answer: 'Resposta parcial',
            phase: 'answering',
            reasoning: 'Analisando o contexto',
          }}
        />
      </ol>,
    );

    expect(screen.getByText('Raciocínio')).toBeInTheDocument();
    expect(screen.getByText('Analisando o contexto')).toBeInTheDocument();
    expect(screen.getByText('Resposta parcial')).toBeInTheDocument();
  });
});
