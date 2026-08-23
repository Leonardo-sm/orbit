# Componentes de UI compartilhados

Coloque aqui apenas primitives reutilizados por pelo menos duas features, como `Button`, `Input`, `Badge` e `Dialog`.

Cada componente deve usar os tokens Orbit, ter story e receber testes de comportamento/acessibilidade quando for interativo. Não inclua padrões de produto específicos de uma feature neste diretório.

Primitives atuais: `Button`, `Input`, `Textarea`, `Select`, `Surface`, `InlineAlert`,
`EmptyState` e `ConfirmationDialog`. Todos usam tokens Orbit; `Select` e
`ConfirmationDialog` encapsulam Radix para preservar comportamento acessível.

Cada componente mora em seu próprio diretório com implementação, story e teste. Consulte
`src/AGENTS.md` para a convenção obrigatória.
