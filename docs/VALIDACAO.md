# VALIDAÇÃO — V0.1.0.1

## Evidência desta entrega

A base foi consolidada dos cinco ZIPs reais: Foundation Complete, Unified Launcher, Movimento-ADM, Network Corrigido e Movement Polish, em ordem. A base 0.1.0 tinha 33 testes Rust; adicionamos um teste de assets e geometria (34 esperados). Os testes anteriores foram mantidos, com expectativa de limites da região ajustada ao tamanho navegável real.

Executado no ambiente de entrega: teste `node tests/movement-network-regression.cjs` com DOM, Canvas e WebSocket simulados, incluindo autenticação simulada, welcome/pong, snapshot, WASD, posição autoritativa, stop, supressão de comandos ociosos e verificação visual de rio, ponte, limite e spawn; `node --check` dos nove arquivos JS; análise TOML, verificação de paths de workspace e include_str!, comparação byte a byte das migrações e integridade do ZIP. Naquele ambiente de entrega não houve compilação Rust (toolchain indisponível), execução no Windows, banco real, navegador real ou teste de carga. Os resultados posteriores no Windows estão registrados abaixo.

## Homologação local — 02/12/2026

Fonte: log do Launcher modo 2 enviado pelo proprietário e relato de homologação funcional. Base de referência: Project X(6).rar; commit exato não informado.

| Comando/etapa | Resultado | Tempo |
|---|---|---|
| cargo fmt --all | exit 0 | 0,3 s |
| cargo fmt --all -- --check | exit 0 | 0,3 s |
| cargo check --workspace --target-dir target | exit 0 | 1,6 s |
| cargo test --workspace --target-dir target | 34 aprovados, 0 falhas | 9,5 s |
| cargo clippy --workspace --all-targets --target-dir target -- -D warnings | exit 0 | 2,9 s |
| cargo build -p project-x-launcher -p project-x-server --target-dir target | exit 0 | 4,7 s |

Distribuição: client-core 1, game-core 17, launcher 1, persistence 0, protocol 0, security 2, server 13. Zero testes ignorados; doc-tests sem casos. Persistence e protocol não têm testes próprios nesta execução.

Launcher: proteção exclusiva ativa, seis verificações aprovadas (estrutura, serviço PostgreSQL 19, porta SQL, porta jogo, executável, autenticação/permissões). READY; confirmação S; servidor iniciado com database=true, meta 20 TPS, abertura do navegador e conexão de jogador registradas. A mensagem sobre _sqlx_migrations existente é informativa; não comprova auditoria de dados.

Referências locais: `logs/build-1796238457371-2416.log`, `logs/launcher-1796238520019-3472.log`, `logs/server-1796238522692-3472.log`.

## Homologação funcional relatada pelo proprietário

- [x] Autenticação
- [x] Cadastro
- [x] Movimentação
- [x] Colisões
- [x] Câmera
- [x] Multiplayer
- [x] Sincronização
- [x] Persistência
- [x] Administração
- [x] Shutdown

10/10 categorias aprovadas. Não há medição individual de FPS/Ping/TPS, evidência detalhada de console, teste de duplicidade de conta/instância ou auditoria de preservação de cada registro SQL; não inferir esses resultados. Teste JS simulado não substitui navegador real. Carga real de 32 jogadores, auditoria de segurança e produção pública seguem pendentes.

**Aceite:** V0.1.0.1 homologada para desenvolvimento local. Repetir testes pertinentes após mudanças. PX-DOC-001 não altera código nem reexecuta testes de gameplay.
