# Frontend Orbit — instruções obrigatórias

Estas regras se aplicam a todo código em `src/`, além das regras do `AGENTS.md` da raiz.

## Componentes compartilhados

Todo componente em `src/shared/ui/` deve ter diretório próprio em _kebab-case_:

```text
src/shared/ui/<nome-do-componente>/
  <nome-do-componente>.tsx
  <nome-do-componente>.stories.tsx
  <nome-do-componente>.test.tsx
```

Os três arquivos são obrigatórios, inclusive para primitives visuais simples. A story documenta
os estados e variantes; o teste cobre o comportamento, semântica ou acessibilidade relevante.
Não crie arquivos soltos diretamente em `src/shared/ui/`, exceto este `AGENTS.md` se houver
instruções específicas futuras, ou o `README.md` de catálogo.

- Um primitive compartilhado só entra em `shared/ui` após uso real em duas ou mais features.
- Componentes de domínio ficam na vertical slice até terem dois consumidores.
- Importe a implementação por caminho direto, por exemplo
  `shared/ui/button/button`, nunca por um barrel `index.ts`.
- Encapsule primitives Radix recorrentes em um componente Orbit; preserve tokens e APIs curtas.
- Instale somente o pacote Radix estritamente necessário, como `@radix-ui/react-dialog`;
  nunca instale o agregador `radix-ui`. Importe diretamente do pacote específico.
- Não defina componentes React dentro de outros componentes; extraia-os e passe props.
- Use ícones do `lucide-react` para controles, navegação e indicadores visuais; não use glifos ou
  emojis como ícones. Importe apenas os ícones usados diretamente do pacote.

## Estilos Tailwind

- Não concentre receitas longas de classes no JSX. Extraia classes compartilhadas, variantes ou
  partes complexas para `<nome-do-componente>.styles.ts` co-localizado com o componente.
- O JSX deve priorizar semântica, estrutura e comportamento. `cn` combina apenas a receita do
  componente, suas variantes e extensões pontuais por `className`.

## Rotas

- Use TanStack Router com rotas baseadas em arquivos em `src/routes/`; o nome do arquivo define a
  URL e a feature continua dona da página e de seus componentes.
- `src/routes/__root.tsx` é responsável somente pela composição de providers, shell persistente e
  `Outlet`. Arquivos de rota fazem a ponte para a feature correspondente, sem regra de domínio ou
  acesso direto a I/O.
- Nunca edite `src/routeTree.gen.ts`: ele é gerado pelo plugin do TanStack Router para Vite.
- Mantenha `tanstackRouter(...)` antes de `react()` no `vite.config.ts`. O plugin é dependência de
  desenvolvimento; o runtime permanece em `@tanstack/react-router`.

## Páginas e features

- Páginas vivem em `src/pages/<nome-em-kebab-case>/` e compõem uma rota, layout e dependências.
- Features vivem em `src/features/` e representam capacidades complexas reutilizáveis, reunindo
  componentes, hooks e estado de apresentação. Uma página consome features; não é uma feature.
- Não crie um componente de feature que replique uma página inteira (por exemplo, `*Workspace`)
  apenas para que a página o renderize. A página deve compor os blocos de feature explicitamente.

## Qualidade

Depois de alterar um componente compartilhado, execute formatação, lint, testes unitários,
Storybook e build aplicáveis. Mantenha `className` previsível com `cn` de `shared/lib/cn`.

## Estado assíncrono

- Toda chamada assíncrona ao Tauri Core usa TanStack Query, por meio de hooks co-localizados em
  `src/features/<slice>/hooks/`. Componentes não criam `useEffect` apenas para buscar dados.
- Queries usam chaves estáveis por domínio; mutations atualizam ou invalidam apenas as chaves
  afetadas. Não use `workspace-refresh.ts` como mecanismo de sincronização.
- Chamadas ao core local usam `networkMode: 'always'`, sem retry automático, refetch por foco ou
  reconexão. O erro visível é traduzido pela feature, sem expor detalhes internos.

## Localização obrigatória

- Nenhum texto visível ao usuário pode ser literal no JSX/TSX: rótulos, títulos, descrições,
  placeholders, mensagens de estado/erro, `aria-label`, `title` e textos de botões usam `t(...)`.
- Adicione as chaves em `src/app/i18n/locales/pt-BR.ts`, agrupadas pelo domínio da tela ou feature,
  antes de usá-las. Não duplique textos entre componentes.
- Esta regra vale para toda alteração de frontend, inclusive componentes compartilhados, páginas,
  stories que exibem conteúdo e estados vazios. Exceções técnicas, como nomes de classes, IDs e
  valores de testes, não são conteúdo de interface.
