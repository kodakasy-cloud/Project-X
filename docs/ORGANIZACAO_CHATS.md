# ORGANIZAÇÃO DOS CHATS — workflow oficial

## Recomendação: 6 chats ativos, não um chat por arquivo

Use um único repositório como fonte de verdade. Se usar um Projeto no ChatGPT, reúna as conversas nesse projeto quando disponível; ainda assim não dependa de memória automática nem de acesso de um chat às mensagens de outro. Cada tarefa começa com a versão/commit atual e arquivos relevantes. Todos os chats usam a mesma documentação versionada. Não carregue logs, target ou credenciais.

| Chat | Nome sugerido | Responsabilidade / propriedade principal | Não alterar sozinho |
|---|---|---|---|
| 01 | PROJETO X · Coordenação & Arquitetura | docs/, README, roadmap, decisões, integração, review de contratos, release e prioridades | Não implementar tudo simultaneamente; consolidar propostas dos outros |
| 02 | PROJETO X · Game Core & Gameplay | crates/game-core/, regras e conteúdo de gameplay, entidades, atributos, progressão, combate e mundo | API, esquema SQL, interface, dependências sem coordenação |
| 03 | PROJETO X · Server & Multiplayer | server/, protocolo em crates/protocol/, ticks, rede, snapshots, autenticação HTTP em coordenação com 05 | Fórmulas de gameplay, layout, migrações sem coordenação |
| 04 | PROJETO X · Client & Interface | client/, crates/client-core/ quando necessário, mapa visual, HUD, controles, câmera, performance visual | Posição autoritativa, regras reais de jogo, protocolo unilateral |
| 05 | PROJETO X · Data & Security | crates/persistence/, crates/security/, migrations/, contas e autorização com 03 | Apagar dados, editar migrações aplicadas, mudar contrato sem coordenação |
| 06 | PROJETO X · Launcher, QA & Performance | crates/launcher/, tools/, BAT, tests/, benchmarks/, infraestrutura local, testes de integração e diagnósticos | Desativar proteções, alterar lógica dos outros módulos sem revisão |

Ao crescer, criar um chat 07 de Conteúdo & Game Design para mapas, NPCs, criaturas, itens, economia e balancing. Por enquanto a coordenação e Chat 02 dividem essa tarefa. Não criar chats extras enquanto a divisão atual for suficiente. O dono de uma área coordena, não tem exclusividade de leitura.

## Fluxo de trabalho para cada tarefa

1. **Coordenação:** abrir uma tarefa com ID (ex.: PX-011-01), objetivo, critérios de aceite, escopo e responsável. Registrar em TAREFAS.md.
2. **Implementação:** enviar o briefing de CONTEXTO_CHAT.md, regras e arquitetura relevantes, estado atual e arquivos reais do módulo. A IA lê o código, lista alterações e riscos, implementa/testa. Uma tarefa por conversa ou por rodada.
3. **Dependências:** se um contrato, migração ou módulo de outro chat precisar mudar, solicitar decisão ao chat 01. Não criar duas soluções concorrentes. Mudanças transversais têm ordem definida: contrato/DB quando necessário → server/game-core → client → QA → integração.
4. **Teste:** QA revisa o diff e valida com comandos apropriados; quem executa no Windows registra resultado real. O chat de implementação não deve declarar testes que não executou.
5. **Integração:** aplicar o patch na branch/base certa, revisar conflitos, testar, atualizar ESTADO_ATUAL, ROADMAP quando necessário, DECISOES se houve escolha relevante, e CHANGELOG. Gerar um novo commit/tag somente após aprovação.

## Git e controle de versões

Repositório local (ou remoto privado se desejar). Não versionar `.env`, logs, target, backups SQL ou senhas. Trabalhar em uma branch por tarefa (ex.: `feat/PX-011-01-character-schema`). Se não usar Git, manter ZIPs numerados e uma pasta base única, mas não sobrescrever patches de áreas distintas sem revisão. Usar Git é preferível.

Não é necessário criar seis cópias permanentes do jogo. Cada chat recebe uma cópia somente dos arquivos necessários, mas a versão oficial permanece no mesmo repositório. Em trabalhos simultâneos, usar branches independentes e integração central.

## Quando o chat ficar longo ou limitado

Antes de trocar, pedir ao chat a ficha de handoff abaixo. Salvar a ficha em `docs/HANDOFF.md` ou em `docs/handoffs/PX-...md` se houver várias tarefas. Revisar e consolidar o estado oficial. No novo chat, anexar a ficha, CONTEXTO_CHAT.md, ESTADO_ATUAL.md, ARQUITETURA.md, REGRAS.md pertinentes e **os arquivos atuais**. Informar explicitamente o commit/versão. Não é necessário enviar todo histórico. Se a IA não puder acessar um arquivo, deve pedir o arquivo ou trabalhar com limites explícitos, não presumir seu conteúdo.

### Prompt de abertura de cada chat (copiar)

> Você está trabalhando no Projeto X. Sua função é [nome do chat] e sua área é [pastas]. Base atual: [versão/commit]. Leia AGENTS.md, docs/CONTEXTO_CHAT.md, docs/ESTADO_ATUAL.md, docs/ARQUITETURA.md, docs/REGRAS.md e docs/ESTRUTURA.md, além dos arquivos reais anexados. Tarefa: [ID, objetivo e critérios]. Preserve o comportamento existente e os contratos; não altere outros módulos sem indicar a dependência e pedir coordenação. Trabalhe em uma tarefa por vez, entregue arquivos/diff e explique testes executados, limitações, decisões e alterações documentais. Nunca invente código não inspecionado, resultados de testes ou funcionalidades. Ao concluir, entregue uma ficha de handoff no modelo oficial.

### Modelo de handoff

```markdown
# PX-XXX — título
Base (versão/commit):
Chat responsável:
Objetivo e critérios de aceite:
Estado: proposta / em implementação / bloqueado / validado
Arquivos lidos:
Arquivos criados/movidos/modificados/removidos:
Alterações realizadas:
Contratos/migrações e impactos em outros módulos:
Comandos executados e resultados reais:
Testes não executados e riscos:
Decisões tomadas e links em docs:
Próximo passo objetivo:
```

## Regra de ouro

O chat não é o repositório. A fonte de verdade é o código atual e os documentos versionados. O chat 01 integra; cada chat especialista executa tarefas limitadas. Não confiar em lembrança de conversas como prova de implementação.
