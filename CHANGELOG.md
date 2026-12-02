# CHANGELOG

## V0.1.0.1 — Architecture Refactoring (2026-12-02, homologada para desenvolvimento local)

- Consolidada base 0.1.0 e correções posteriores (Unified Launcher, Movimento/ADM, Network Corrigido e Movement Polish).
- Movidos `web/` para `client/` e `crates/server/` para `server/`; ajustados manifests, assets, diagnóstico e regressão.
- Separados bundles JS em DOM, autenticação, status, rede, movimento, terreno, colisão visual e gráficos. URLs públicas preservadas.
- Separado servidor em app, módulos de HTTP/assets, rede/connection, auth, admin, config, simulation/player.
- Separados repositórios SQL e erro/conexão, contratos do protocolo e middleware. API Rust pública preservada.
- Game-core: relógio/geometria/mapa, simulação e movimento organizados. Região lógica alinhada com 1280×896; servidor fornece geometria de colisão ao cliente.
- Removidos do pacote BAT duplicado, scripts PowerShell legados e notas de instalação antigas. Nenhum dado do usuário removido; instalar em pasta nova.
- Documentação canônica, catálogo de arquivos, instruções para IAs, organização inicial de 6 chats (substituída por 3 departamentos na PX-DOC-001), handoff e quadro de tarefas.
- Novo teste Rust de rotas/assets, regressão JS adaptada. Migrações SQL inalteradas. Sem dependências novas. Cargo permanece 0.1.0.
- Homologação local: 34/34 testes Rust, Clippy sem warnings, build, diagnóstico 6/6, servidor iniciado com PostgreSQL e 10/10 categorias funcionais confirmadas pelo proprietário. Consulte docs/VALIDACAO.md.
- PX-DOC-001: oficializada a divisão em Principal, Backend e Frontend; documentação consolidada sem alteração de código, migrações ou versão Cargo. Character Core segue em planejamento. Auditoria de segurança e carga real pendentes.

## V0.1.0 e patches

Fundação, posições persistentes, autosave/shutdown, Launcher unificado, provisionamento ADM local, correções de movimento e rede e melhorias de fluidez. Histórico de fases em docs/ROADMAP.md.
