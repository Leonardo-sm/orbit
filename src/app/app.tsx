import { RouterProvider } from '@tanstack/react-router';

import { QueryProvider } from './providers/query-provider';
import { router } from './router';

/** Root composition for the Orbit WebView. */
export function App() {
  return (
    <QueryProvider>
      <RouterProvider router={router} />
    </QueryProvider>
  );
}
