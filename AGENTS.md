# Orbit — instruções para agentes

Estas regras são obrigatórias. Leia este arquivo antes de planejar, criar ou alterar código.

## Arquitetura: frontend fino, Rust como núcleo

O Orbit é um aplicativo desktop Tauri com duas camadas claramente separadas:

```text
React / WebView                 Rust / Tauri Core
------------------------------- -------------------------------------------
Apresentação e interação        Regras de negócio e casos de uso
Estado efêmero da interface     Persistência, migrações e busca local
Roteamento e composição visual  Git, branches, worktrees e processos locais
Formulários e validação de UX   Integrações: Jira, runtimes de agente, IDE
Chamadas tipadas ao Tauri       Autorização, segurança, políticas e auditoria
Renderização de eventos         Orquestração, pipelines, filas e retomada
                               Normalização de eventos e contratos de domínio
```

**Regra principal:** tudo que tenha valor fora de uma tela, possa ser reutilizado por outra interface, envolva I/O, determine uma decisão de domínio ou tenha efeito externo pertence ao Rust.

## O que pode ficar no frontend

- Componentes, layout, acessibilidade, estilos e feedback visual.
- Estado de UI temporário: aba selecionada, modal aberto, filtro, ordenação, expansão de painel e rascunho local de formulário.
- Formatação para apresentação: datas, status, texto e agrupamentos visuais.
- Validações destinadas apenas a melhorar a experiência antes do envio.
- Consumo de comandos e eventos tipados oferecidos pelo Tauri Core.

### Organização do frontend

- Use arquitetura **vertical slice**: cada capacidade mora em `src/features/<nome-em-kebab-case>/` com seus componentes, hooks de UI, tipos de apresentação, stories e testes co-localizados.
- Use `src/app/` somente para composição do aplicativo, providers, rotas e estilos globais; use `src/shared/` somente para elementos realmente reutilizados entre duas ou mais slices.
- Nomes de diretórios usam `kebab-case`; componentes React usam `PascalCase`; hooks usam `useNome`; arquivos em geral usam `kebab-case` (com exceção de convenções como `*.test.tsx` e `*.stories.tsx`).
- Stories e testes ficam ao lado da unidade que documentam/validam. Não crie pastas globais de componentes, hooks ou testes.
- Formate sempre com Prettier e faça o lint/teste aplicável antes de concluir uma mudança no frontend.
- Para UI, siga a estratégia em `plan/11-sistema-de-design.md`: Tailwind e tokens Orbit para estilo; Radix para comportamento acessível complexo; componentes compartilhados somente em `src/shared/ui/` após uso real em mais de uma slice. Não use shadcn/ui.

## O que deve ficar no Rust

- Entidades, estados, transições e invariantes de domínio.
- Criação/edição de iniciativas, tarefas, briefs, decisões, artefatos e timeline.
- Todo acesso a banco, filesystem, Git, worktrees, terminal, processos e credenciais.
- Integração com Codex, Jira e qualquer serviço externo.
- Criação, execução, pausa, retomada e cancelamento de agentes e pipelines.
- Permissões, aprovações, orçamento, rate limits, políticas de segurança e logs de auditoria.
- Validação de negócio e tratamento de conflitos/erros recuperáveis.
- Conversão e normalização de dados de integrações em contratos estáveis para a UI.

## Antes de escrever código

1. Leia os documentos relevantes em `plan/`, principalmente o escopo do MVP e a arquitetura conceitual.
2. Identifique a camada correta. Se houver dúvida, implemente a lógica no Rust e mantenha o frontend como consumidor.
3. Defina ou atualize o contrato tipado entre frontend e backend antes de criar a tela.
4. Preserve o modelo de domínio e as políticas no backend; não replique regras em TypeScript.
5. Para toda operação com efeito externo ou difícil de reverter, defina uma etapa explícita de prévia e aprovação.

## Regras de fronteira

- Componentes React não executam comandos de shell, Git ou acesso direto ao filesystem.
- O frontend não chama Jira, Codex ou qualquer API externa diretamente.
- Não persistir segredos, tokens, regras de negócio ou estado operacional no `localStorage`.
- Não decidir no frontend se uma transição de iniciativa/tarefa é válida; solicitar ao backend e exibir o resultado.
- Eventos de execução chegam à UI a partir de eventos normalizados do backend, nunca do parsing de stdout dentro do WebView.
- Cada comando Tauri tem entrada/saída tipada, erro explícito e autorização definida no Rust.
- Evite comandos genéricos que virem uma API paralela de shell; prefira casos de uso específicos do domínio.

## Organização sugerida

```text
src/                  # React: telas, componentes, hooks e estado de UI
src-tauri/src/
  domain/             # entidades, regras e contratos de domínio
  application/        # casos de uso e orquestração
  infrastructure/     # SQLite, Git, filesystem, Jira, Codex e processos
  commands/           # fronteira Tauri: DTOs e handlers finos
  events/             # eventos normalizados emitidos para o WebView
```

Adapte a estrutura quando necessário, mas preserve as dependências: `commands → application → domain` e `infrastructure` implementa portas utilizadas por `application`. O domínio não depende de Tauri, React ou integrações concretas.

## Qualidade e mudanças

- Prefira mudanças pequenas, testáveis e alinhadas ao MVP.
- Teste regras de domínio e casos de uso no Rust; teste componentes e comportamento visual no frontend quando aplicável.
- Não introduza um novo runtime de agente ou uma nova integração sem passar pelo contrato de adaptador definido no plano.
- Plugins de terceiros estão fora do MVP, mas preserve a futura extensibilidade: exponha casos de uso Rust específicos com contratos tipados, eventos normalizados e autorização centralizada; não crie comandos genéricos de infraestrutura para a UI.
- Atualize os documentos em `plan/` quando uma decisão de arquitetura, escopo ou contrato mudar.
- Não exponha tokens, conteúdo sensível, caminhos privados ou logs completos em erros mostrados na interface.
