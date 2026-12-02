# ESTRUTURA — catálogo dos arquivos reais

Arquivos nesta entrega, não uma árvore idealizada. Não criar pastas vazias para funcionalidades ainda não implementadas. `target/`, `logs/`, `.env` e `Cargo.lock` local podem aparecer após a execução; não fazem parte do ZIP (preserve o lockfile existente e versione-o quando gerado).

## Árvore de referência

```text
Project X/
├── client/       # interface do navegador
│   ├── index.html
│   ├── src/     # auth, core, game, network, ui
│   ├── styles/
│   └── public/assets/
├── server/      # aplicação Axum/Tokio
│   ├── Cargo.toml
│   └── src/     # app, auth, admin, config, http, network, simulation
├── crates/      # bibliotecas e Launcher
│   ├── game-core/
│   ├── protocol/
│   ├── persistence/
│   ├── security/
│   ├── client-core/
│   └── launcher/
├── migrations/  # 0001–0004, imutáveis
├── content/     # dados do RPG (futuro)
├── tools/       # Guard Windows
├── tests/       # regressão de integração simulada
├── benchmarks/  # medições futuras
├── infrastructure/ # implantação futura
├── docs/        # visão, regras, estado, decisões, workflow
├── AGENTS.md
├── CHANGELOG.md
├── Cargo.toml
├── Iniciar-Projeto-X.bat
└── README.md
```

## Arquivos e responsabilidades

### Raiz

| Caminho | Responsabilidade |
|---|---|
| `.env.example` | Modelo de variáveis, sem senha; não é carregado automaticamente. |
| `.gitignore` | Exclusão de artefatos, logs, segredos e backups. |
| `AGENTS.md` | Instruções permanentes para IAs e colaboradores; leia antes de trabalhar. |
| `CHANGELOG.md` | Histórico das entregas e alterações. |
| `Cargo.toml` | Workspace, membros, versão, dependências compartilhadas e lint unsafe_code=forbid. |
| `Iniciar-Projeto-X.bat` | Entrada única; compila Guard temporário, executa e mantém terminal aberto. |
| `README.md` | Instalação, execução e índice da documentação. |
| `rust-toolchain.toml` | Canal estável e componentes rustfmt/clippy. |

### Cliente

| Caminho | Responsabilidade |
|---|---|
| `client/index.html` | Estrutura de login/cadastro, HUD, cenário, debug e referências de scripts. |
| `client/public/assets/README.md` | Reserva para recursos gráficos; pipeline futuro. |
| `client/src/auth/accounts.js` | Formulário, regras de senha no cliente, sessão, login/cadastro/logout. |
| `client/src/core/dom.js` | Helper de acesso ao DOM. |
| `client/src/game/collision.js` | Validação visual com dados PX_MAP recebidos; não autoritativa. |
| `client/src/game/graphics.js` | Orquestra Canvas, comandos, câmera, zoom, interpolação, previsão e FPS. |
| `client/src/game/terrain.js` | Desenha terreno medieval em canvas pré-renderizado. |
| `client/src/network/movement-channel.js` | Transmissão de px-move com controle de conexão/buffer, contadores e watchdog. |
| `client/src/network/websocket.js` | Conexão autenticada, ping/pong, snapshots, estado, reconexão e métricas. |
| `client/src/ui/simulation-status.js` | Consulta métricas TPS, ticks, regiões e entidades. |
| `client/src/ui/world-status.js` | Consulta mundo, hora, versão e prontidão do banco. |
| `client/styles/graphics.css` | Estilos Canvas, controles e HUD de desempenho. |
| `client/styles/main.css` | Estilos de layout, login e interface. |

### Servidor

| Caminho | Responsabilidade |
|---|---|
| `server/Cargo.toml` | Manifesto do pacote server; dependências e lints do workspace. |
| `server/src/admin/mod.rs` | Provisionamento ADM exclusivamente pelo terminal, com confirmação. |
| `server/src/app.rs` | Composição, conexão SQL, tarefas de limpeza, autosave, HTTP e desligamento. |
| `server/src/auth/mod.rs` | Estado de autenticação, limites, cookies, handlers HTTP de contas. |
| `server/src/config/mod.rs` | Leitura de endereço e restrição loopback. |
| `server/src/http/assets.rs` | HTML/CSS/JS incorporados, ordem dos bundles, geometria PX_MAP. |
| `server/src/http/mod.rs` | Router, health/ready/world e testes HTTP. |
| `server/src/main.rs` | Entrada Tokio e declaração dos módulos. |
| `server/src/network/connection.rs` | Ciclo WS, rate limit, heartbeat, envio e recepção de comandos/snapshots. |
| `server/src/network/mod.rs` | Handshake WebSocket, validação origem/sessão/capacidade e testes. |
| `server/src/simulation/mod.rs` | Estado compartilhado, loop Tokio, jogadores, autosave, métricas e testes. |
| `server/src/simulation/player.rs` | Comandos de jogador, snapshot regional e Drop/desconexão. |

### Game Core

| Caminho | Responsabilidade |
|---|---|
| `crates/game-core/Cargo.toml` | Manifesto do pacote game-core; dependências e lints do workspace. |
| `crates/game-core/src/entities/components.rs` | EntityId, tipos, orientação, Transform e Entity. |
| `crates/game-core/src/entities/mod.rs` | Interface pública das entidades. |
| `crates/game-core/src/entities/registry.rs` | Registro ordenado, spawn, despawn, realocação, limite e erros. |
| `crates/game-core/src/lib.rs` | Exporta os módulos de regras. |
| `crates/game-core/src/movement/mod.rs` | Velocidade, validação de direção, movimento fixo e colisões. |
| `crates/game-core/src/simulation/mod.rs` | Estado lógico, ticks e operações de entidades; testes. |
| `crates/game-core/src/world/clock.rs` | Conversão de tempo Unix para relógio do mundo. |
| `crates/game-core/src/world/geometry.rs` | Position, Region e limites válidos. |
| `crates/game-core/src/world/map.rs` | Dimensões, raio e retângulos de colisão canônicos. |
| `crates/game-core/src/world/mod.rs` | Interface pública de mundo e mapa. |

### Persistence

| Caminho | Responsabilidade |
|---|---|
| `crates/persistence/Cargo.toml` | Manifesto do pacote persistence; dependências e lints do workspace. |
| `crates/persistence/build.rs` | Recompila quando migrações mudam. |
| `crates/persistence/src/database.rs` | Conexão, pool, migrações e health check. |
| `crates/persistence/src/error.rs` | Erros de conexão/migração sanitizados. |
| `crates/persistence/src/lib.rs` | Facade Database sobre PgPool; declara módulos. |
| `crates/persistence/src/repositories/accounts.rs` | Criação de conta e credenciais. |
| `crates/persistence/src/repositories/mod.rs` | Declara repositórios por domínio. |
| `crates/persistence/src/repositories/permissions.rs` | Provisionamento admin e consulta de perfil/role. |
| `crates/persistence/src/repositories/positions.rs` | Carregamento e gravação transacional de posições. |
| `crates/persistence/src/repositories/sessions.rs` | Criação, consulta, revogação e limpeza de sessões. |

### Protocol

| Caminho | Responsabilidade |
|---|---|
| `crates/protocol/Cargo.toml` | Manifesto do pacote protocol; dependências e lints do workspace. |
| `crates/protocol/src/entity.rs` | DTO VisualEntity. |
| `crates/protocol/src/http.rs` | DTO WorldStatus. |
| `crates/protocol/src/lib.rs` | Reexporta contratos públicos sem mudar API. |
| `crates/protocol/src/network.rs` | Enums ClientMessage e ServerMessage. |
| `crates/protocol/src/version.rs` | Constantes API v1 e WS v3. |

### Security

| Caminho | Responsabilidade |
|---|---|
| `crates/security/Cargo.toml` | Manifesto do pacote security; dependências e lints do workspace. |
| `crates/security/src/auth.rs` | Normalização/validação, hash Argon2id e tokens. |
| `crates/security/src/http.rs` | Validação Host e cabeçalhos de segurança. |
| `crates/security/src/lib.rs` | Exporta auth e middleware. |

### Client Core

| Caminho | Responsabilidade |
|---|---|
| `crates/client-core/Cargo.toml` | Manifesto do pacote client-core; dependências e lints do workspace. |
| `crates/client-core/src/lib.rs` | Validação/interpretação do relógio via protocolo; ainda não integrado ao navegador. |

### Launcher e ferramentas

| Caminho | Responsabilidade |
|---|---|
| `crates/launcher/Cargo.toml` | Manifesto do pacote launcher; dependências e lints do workspace. |
| `crates/launcher/src/database.rs` | URL de conexão com encoding, autenticação e permissões SQL. |
| `crates/launcher/src/diagnostics.rs` | Verificações de estrutura, ferramentas, serviço e portas. |
| `crates/launcher/src/main.rs` | Coordena diagnóstico, banco, menu preparado, S/N e opção ADM. |
| `crates/launcher/src/report.rs` | Exibe e salva resultados de diagnóstico. |
| `crates/launcher/src/startup.rs` | Executa servidor, coleta logs, verifica prontidão e abre navegador. |
| `tools/launcher_guard.rs` | Ferramenta Windows standalone; lock, processos, PID, modo, Cargo e logs. FFI unsafe isolada fora do workspace. |

### Migrações, conteúdo, testes e infraestrutura

| Caminho | Responsabilidade |
|---|---|
| `benchmarks/README.md` | Reserva de medição de desempenho; não comprova carga. |
| `content/README.md` | Reserva de dados de conteúdo, ainda não carregados. |
| `infrastructure/README.md` | Reserva de implantação futura. |
| `migrations/0001_world_metadata.sql` | Tabela de metadados do mundo. |
| `migrations/0002_accounts.sql` | Tabelas accounts/sessions e índices. |
| `migrations/0003_character_positions.sql` | Posição persistente vinculada a account_id e constraints. |
| `migrations/0004_account_roles.sql` | Adiciona role player/admin. |
| `tests/README.md` | Como rodar testes e seus limites. |
| `tests/movement-network-regression.cjs` | Teste simulado de login, WS, geometria, comandos e posições. |

### Documentação

| Caminho | Responsabilidade |
|---|---|
| `docs/ARQUITETURA.md` | Dependências, fluxos, rotas, banco. |
| `docs/CONTEXTO_CHAT.md` | Briefing enxuto para novas conversas. |
| `docs/DECISOES.md` | ADRs e justificativas. |
| `docs/DESENVOLVIMENTO.md` | Comandos, práticas e padrão de contribuição. |
| `docs/DIAGNOSTICO.md` | Localização de problemas e logs. |
| `docs/ESTADO_ATUAL.md` | Estado real, pendências e dívida técnica. |
| `docs/ESTRUTURA.md` | Este catálogo de caminhos. |
| `docs/HANDOFF.md` | Resumo de entrega e retomada atual. |
| `docs/ORGANIZACAO_CHATS.md` | Divisão de três departamentos, workflow, prompt e handoff. |
| `docs/REGRAS.md` | Regras existentes e futuras, explicitamente diferenciadas. |
| `docs/ROADMAP.md` | Fases, prioridades e critérios de aceite. |
| `docs/TAREFAS.md` | Quadro operacional e dependências. |
| `docs/VALIDACAO.md` | Testes executados, limites e checklist. |
| `docs/VISAO.md` | Identidade e pilares. |

## Caminhos antigos e novos

- `web/` foi substituído por `client/`; app.js e graphics.js agora são **URLs**, não arquivos na raiz do cliente.
- `crates/server/` foi movido a `server/`; o nome `project-x-server` continua igual. `routes.rs` virou `http/mod.rs` + `http/assets.rs`. `network.rs` virou `network/mod.rs` + `network/connection.rs`; `simulation.rs` virou `simulation/mod.rs` + `simulation/player.rs`.
- `game-core/src/world.rs`, `simulation.rs`, `movement.rs` passaram a módulos de pasta. `persistence/src/lib.rs` mantém o tipo público, consultas foram para repositórios. `protocol/src/lib.rs` reexporta contratos separados.
- Removidos do pacote os BAT/PS1 duplicados e notas antigas; nenhuma alteração na base de dados.
- Novo arquivo JS? Atualize `server/src/http/assets.rs`, diagnóstico de estrutura se essencial, e o teste de regressão; não crie uma rota insegura de acesso ao disco.

## Responsabilidade operacional

01: documentação; 02: servidor, crates de domínio/protocolo/persistência/segurança/launcher, migrations, content, tools, infrastructure (quando existir) e BAT; 03: client e client-core. Tests e benchmarks por domínio. Esta divisão não implica criação de diretórios novos.
