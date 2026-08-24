import { memo } from 'react';
import ReactMarkdown from 'react-markdown';
import type { Components } from 'react-markdown';
import remarkGfm from 'remark-gfm';

const remarkPlugins = [remarkGfm];
const components: Components = {
  a: ({ children, ...props }) => (
    <a
      {...props}
      className="font-medium text-orbit-accent underline decoration-orbit-accent/45 underline-offset-4 hover:decoration-orbit-accent"
      rel="noreferrer noopener"
      target="_blank"
    >
      {children}
    </a>
  ),
  blockquote: ({ children }) => (
    <blockquote className="my-3 border-l-2 border-orbit-accent/60 pl-4 text-orbit-workspace-muted">
      {children}
    </blockquote>
  ),
  code: ({ children, className, ...props }) => (
    <code
      {...props}
      className={`${className ?? ''} rounded bg-orbit-workspace-subtle px-1.5 py-0.5 font-mono text-[0.88em]`}
    >
      {children}
    </code>
  ),
  h1: ({ children }) => <h1 className="mb-3 mt-5 text-xl font-semibold">{children}</h1>,
  h2: ({ children }) => <h2 className="mb-2 mt-5 text-lg font-semibold">{children}</h2>,
  h3: ({ children }) => <h3 className="mb-2 mt-4 text-base font-semibold">{children}</h3>,
  hr: () => <hr className="my-5 border-orbit-workspace-border" />,
  li: ({ children }) => <li className="my-1 pl-1">{children}</li>,
  ol: ({ children }) => <ol className="my-3 list-decimal space-y-1 pl-6">{children}</ol>,
  p: ({ children }) => <p className="my-2 first:mt-0 last:mb-0">{children}</p>,
  pre: ({ children }) => (
    <pre className="my-3 max-w-full overflow-x-auto rounded-orbit-md border border-orbit-workspace-border bg-orbit-workspace-subtle p-4 text-xs leading-6 [&_code]:bg-transparent [&_code]:p-0">
      {children}
    </pre>
  ),
  table: ({ children }) => (
    <div className="my-4 max-w-full overflow-x-auto">
      <table className="w-full border-collapse text-left text-xs">{children}</table>
    </div>
  ),
  td: ({ children }) => (
    <td className="border border-orbit-workspace-border px-3 py-2 align-top">{children}</td>
  ),
  th: ({ children }) => (
    <th className="border border-orbit-workspace-border bg-orbit-workspace-subtle px-3 py-2 font-semibold">
      {children}
    </th>
  ),
  ul: ({ children }) => <ul className="my-3 list-disc space-y-1 pl-6">{children}</ul>,
};

export const MarkdownMessage = memo(function MarkdownMessage({ content }: { content: string }) {
  return (
    <div className="min-w-0 max-w-full break-words">
      <ReactMarkdown components={components} remarkPlugins={remarkPlugins} skipHtml>
        {content}
      </ReactMarkdown>
    </div>
  );
});
