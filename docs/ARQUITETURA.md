# ARQUITETURA

## Modelo atual: monólito modular

Um processo servidor Rust serve HTML/CSS/JavaScript e API HTTP, autentica sessões e executa a simulação. O PostgreSQL armazena dados persistentes. O navegador renderiza, captura controles e recebe snapshots. Não há microserviços, Redis, Docker, React, Vite, PixiJS ou WASM neste estágio. O crate client-core é uma biblioteca pequena e ainda não é usado no navegador.

```mermaid
flowchart LR
  C[client: navegador] <-->|HTTP e WebSocket| S[server: Axum e Tokio]
  S --> G[game-core: regras]
  S --> P[protocol: DTOs]
  S --> Q[security: autenticação e middleware]
  S --> D[persistence: repositórios SQLx]
  D <--> DB[(PostgreSQL)]
  CC[client-core: biblioteca futura] --> P
  L[Launcher e Guard] --> S
```

## Dependências reais

- `server` depende de game-core, protocol, persistence, security, Axum, Tokio, Serde, tracing e rpassword (operação ADM local).
- `game-core` não depende de rede, banco nem interface. `world` fornece geometria e tempo; `movement` valida e avança; `entities` mantém o registro; `simulation` compõe o estado e ticks.
- `protocol` depende de Serde; tipos públicos são reexportados em `lib.rs`.
- `persistence` depende de SQLx. Métodos continuam expostos pelo tipo `Database`, com implementações divididas por domínio.
- `security` usa Axum para middleware e Argon2/RNG/SHA-256/hex para autenticação.
- `client-core` depende de protocol. `launcher` usa Tokio, SQLx, rpassword e percent-encoding; Guard compilado separadamente via rustc e APIs Windows.

## Fluxos principais

**Login:** client/src/auth/accounts.js → POST /api/v1/accounts/login → server/src/auth/mod.rs → persistence/accounts → security/auth. Cookie `px_session` HttpOnly, SameSite=Strict. Token aleatório; o banco guarda hash do token. GET /me retorna identidade da própria conta e role. Cadastro e login têm limites globais de desenvolvimento; não são defesa completa de produção.

**Entrada e movimento:** navegador abre WS /api/v1/network após autenticação; handshake valida Host/Origin, sessão, capacidade e unicidade de conta. O servidor recupera posição e cria entidade. O cliente envia `move {dx,dy}`, nunca posição final. O loop Tokio executa 20 TPS (50 ms), velocidade 160 unidades/s, timeout de entrada 350 ms. O servidor envia `world_frame` a 10 Hz, com posição autoritativa e entidades da região. O cliente usa interpolação e previsão visual de até 80 ms, não reconciliação completa. O ping é ida e volta ao servidor por `ping`/`pong` WebSocket, não velocidade geral da internet. FPS é renderização do Canvas.

**Mapa:** `crates/game-core/src/world/map.rs` contém dimensões 1280×896, raio 10 e 22 retângulos sólidos. `geometry.rs` usa as mesmas dimensões para a região lógica. `server/src/http/assets.rs` serializa esses dados em `PX_MAP` no script gráfico. `client/src/game/collision.js` usa esses dados para previsão visual. A pintura do terreno em `terrain.js` ainda é manual: ao alterar geografia, revisar desenho e SQL de limites juntos. Não existe editor de mapas nem carregador de regiões por conteúdo.

**Persistência:** `Feed::join_saved` recupera a posição; estado pendente tem prioridade sobre valor antigo do banco. `Feed::flush` coleta posições sob mutex, libera o mutex antes da operação SQL, serializa salvamentos com gate assíncrono e grava em transação. Autosave 10 s, desconexão conserva estado pendente, desligamento tenta gravação final. Falhas e término forçado podem perder progresso. Posições são por conta; Character Core deve introduzir identidade persistente própria.

**Inicialização:** BAT → Guard Windows (lock, inspeção de PID/caminho, autorização de término, porta) → modo rápido ou diagnóstico → build conjunto → Native Launcher (verificação SQL, confirmação S/N) → servidor → /ready → navegador. Modo 3 apenas provisiona ADM local. Execução direta do Cargo não passa pelo Guard.

## Rotas públicas (compatíveis com API v1 / WS v3)

| Rota | Responsabilidade |
|---|---|
| GET / | HTML |
| GET /styles.css e /graphics.css | CSS embutido |
| GET /app.js | Bundle clássico: DOM, status, autenticação, WS, métricas, canal de movimento |
| GET /graphics.js | PX_MAP + terreno + colisão visual + renderizador/controlador |
| GET /api/v1/health | Processo responde |
| GET /api/v1/ready | Banco responde |
| GET /api/v1/world | Versão, dia e relógio |
| GET /api/v1/simulation | Métricas lógicas agregadas |
| POST /api/v1/accounts/register, login, logout | Operações de conta |
| GET /api/v1/accounts/me | Sessão própria |
| GET /api/v1/network | Upgrade WebSocket autenticado |

Os scripts são arquivos separados no repositório e concatenados em ordem por `include_str!` / `concat!` no servidor, sem Node obrigatório, sem acesso arbitrário ao filesystem por URL. **Recompile após alterar client/**. Não são ES Modules isolados ainda; compartilham estado no bundle. Em uma futura migração para ES Modules/PixiJS, preservar CSP e contratos e adaptar testes.

## Banco de dados

| Migração | Objetos |
|---|---|
| 0001_world_metadata.sql | world_metadata |
| 0002_accounts.sql | accounts, sessions, índices |
| 0003_character_positions.sql | character_positions (account_id, x, y, updated_at) |
| 0004_account_roles.sql | role player/admin em accounts |

As quatro migrações estão preservadas byte a byte. Nunca editar migração aplicada. Não registrar senha, cookie, token ou URL com credenciais. SQLx executa migrações ao conectar, não no diagnóstico simples do Launcher. Não publicar HTTP sem TLS, revisão de cookies, rate limit por identidade/IP, política de senhas, observabilidade e testes de carga/segurança.

## Governança

A arquitetura técnica permanece inalterada na PX-DOC-001. Departamento 01 coordena contratos e integração; 02 mantém servidor e domínio; 03 mantém apresentação. Ver ORGANIZACAO_CHATS.md. A homologação local não implica prontidão pública.
