# ORGANIZAÇÃO DE CHATS — três departamentos oficiais

Vigente desde 02/12/2026 (PX-DOC-001). Substitui a organização anterior de seis chats; não muda a arquitetura técnica.

| Departamento | Responsabilidade | Limites |
|---|---|---|
| 01 — Principal | Planejamento, arquitetura, integração, roadmap, docs/, README.md, AGENTS.md, CHANGELOG.md | Pode ler tudo; não assume implementação dos especialistas automaticamente |
| 02 — Backend | server/, crates/game-core/, crates/protocol/, crates/persistence/, crates/security/, crates/launcher/, migrations/, content/, tools/, infrastructure/ e BAT; testes de servidor | Não modifica interface, HUD, sprites, câmera ou renderização unilateralmente |
| 03 — Frontend | client/, crates/client-core/, gráficos, HUD, câmera, controles, rede cliente, testes visuais | Não altera autoridade, SQL, autenticação ou contratos unilateralmente |

Tests/ e benchmarks/ têm dono conforme domínio; infraestrutura futura não implica diretório existente. QA é responsabilidade dos especialistas com integração pelo 01. Contratos pertencem ao Backend, mas mudanças precisam de coordenação e revisão do Frontend.

## Fluxo de trabalho

1. Principal define objetivo, regras, departamento, arquivos, ordem, prompt e critérios de aceite; registra tarefa e dependências.
2. Proprietário autoriza implementação. Envia aos especialistas a base real, docs relevantes e tarefa; chats não se comunicam automaticamente.
3. Backend trabalha contrato/DB/domínio/servidor quando necessário; Frontend integra após contrato estável. Alterações puramente visuais podem ir diretamente ao 03. Não modificar área alheia sem aprovação.
4. Cada departamento executa testes pertinentes e entrega handoff com resultados reais, limitações, arquivos e impactos. Proprietário executa validação Windows quando necessário.
5. Principal revisa integração, consolida docs, registra aceite e encaminha próxima etapa. Commit/tag somente mediante aprovação.

## Git e controle de versões

Repositório local (ou remoto privado se desejar). Não versionar `.env`, logs, target, backups SQL ou senhas. Trabalhar em uma branch por tarefa (ex.: `feat/PX-011-01-character-schema`). Se não usar Git, manter ZIPs numerados e uma pasta base única, mas não sobrescrever patches de áreas distintas sem revisão. Usar Git é preferível.

Não é necessário criar três cópias permanentes do jogo. Cada chat recebe uma cópia somente dos arquivos necessários, mas a versão oficial permanece no mesmo repositório. Em trabalhos simultâneos, usar branches independentes e integração central.

## Quando o chat ficar longo ou limitado

Antes de trocar, pedir ao chat a ficha de handoff abaixo. Salvar a ficha em `docs/HANDOFF.md` ou em `docs/handoffs/PX-...md` se houver várias tarefas. Revisar e consolidar o estado oficial. No novo chat, anexar a ficha, CONTEXTO_CHAT.md, ESTADO_ATUAL.md, ARQUITETURA.md, REGRAS.md pertinentes e **os arquivos atuais**. Informar explicitamente o commit/versão. Não é necessário enviar todo histórico. Se a IA não puder acessar um arquivo, deve pedir o arquivo ou trabalhar com limites explícitos, não presumir seu conteúdo.

### Prompt de abertura de cada chat (copiar)

> Você está trabalhando no Projeto X. Sua função é [nome do chat] e sua área é [pastas]. Base atual: [versão/commit]. Leia AGENTS.md, docs/CONTEXTO_CHAT.md, docs/ESTADO_ATUAL.md, docs/ARQUITETURA.md, docs/REGRAS.md e docs/ESTRUTURA.md, além dos arquivos reais anexados. Tarefa: [ID, objetivo e critérios]. Preserve o comportamento existente e os contratos; não altere outros módulos sem indicar a dependência e pedir coordenação. Trabalhe em uma tarefa por vez, entregue arquivos/diff e explique testes executados, limitações, decisões e alterações documentais. Nunca invente código não inspecionado, resultados de testes ou funcionalidades. Ao concluir, entregue uma ficha de handoff no modelo oficial.

### Modelo de handoff

```markdown
# PX-XXX — título
Base (versão/commit):
Departamento responsável:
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

O chat não é o repositório. A fonte de verdade é o código atual e os documentos versionados. O Departamento 01 integra; cada departamento especialista executa tarefas limitadas. Não confiar em lembrança de conversas como prova de implementação.
