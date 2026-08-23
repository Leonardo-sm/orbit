import type { Preview } from '@storybook/react-vite';

import '../src/app/styles/global.css';

const preview = {
  parameters: {
    a11y: {
      test: 'error',
    },
    controls: {
      matchers: {
        color: /(background|color)$/i,
        date: /Date$/i,
      },
    },
  },
  tags: ['autodocs'],
} satisfies Preview;

export default preview;
