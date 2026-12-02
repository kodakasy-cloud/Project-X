# CONTEXTO PARA NOVO CHAT — leitura rápida

Projeto X: RPG Sandbox 2D top-down medieval multiplayer no navegador. Prioridade: qualidade, segurança, otimização, arquitetura modular e expansão gradual. Windows nativo, sem Docker. Base documental V0.1.0.1 (Cargo 0.1.0); homologada localmente em 02/12/2026: 34/34 Rust, 6/6 diagnóstico e 10/10 categorias funcionais relatadas. Produção não homologada.

## Stack e limites atuais

Rust 2024 workspace; Axum 0.8; Tokio; SQLx/PostgreSQL 19; Serde; Argon2id; tracing; HTML/CSS/JavaScript clássico e Canvas 2D. API v1, WS v3, loopback 127.0.0.1:3100; PostgreSQL 127.0.0.1:5432. Sem PixiJS, Vite, WASM ou Node obrigatório. 20 TPS, snapshots 10 Hz, 32 jogadores configurados, 160 unidades/s, mapa 1280×896, autosave 10 s, uma entidade por conta. Ping/FPS visíveis. ADM local pelo Launcher, sem poderes de jogo. Sem credenciais nos arquivos.

## Onde trabalhar

- client/: interface, auth visual, rede cliente, Canvas, HUD, controles, câmera.
- server/: HTTP, autenticação, WebSocket, loop Tokio, jogadores e lifecycle.
- crates/game-core/: regras autoritativas, entidades, movimento, mapa, relógio.
- crates/protocol/: contratos; crates/persistence/: SQL; crates/security/: segurança.
- crates/client-core/: biblioteca de validação (WASM futuro); crates/launcher/ e tools/: inicialização.
- migrations/: histórico SQL imutável; docs/: fonte de verdade de design e arquitetura.

## Regras para contribuir

Ler AGENTS.md, ESTADO_ATUAL.md, ARQUITETURA.md, ESTRUTURA.md e REGRAS.md. Trabalhar por tarefa, com os arquivos reais e base/commit. Preservar protocolo, banco e Launcher; não editar migrações aplicadas; não registrar credenciais; não desativar Clippy. Rodar testes possíveis e declarar os pendentes. Entregar handoff ao Principal, que consolida documentação. Próxima etapa em planejamento, sem autorização de implementação: Character Core 0.1.1 (identidade própria, criação/seleção, migração de posição). Atributos, inventário, combate e sobrevivência ainda não existem.

## Departamentos oficiais

01 Principal — coordenação, arquitetura e docs. 02 Backend — server, game-core, protocol, persistence, security, launcher, migrations, content, tools e infrastructure. 03 Frontend — client e client-core. Testes por domínio; contratos e integração coordenados pelo 01. Ver ORGANIZACAO_CHATS.md.
