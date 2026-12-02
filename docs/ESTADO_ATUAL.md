# ESTADO ATUAL — V0.1.0.1 (homologada para desenvolvimento local)

Última revisão documental: 2026-12-02. Base reconstruída dos pacotes entregues, sem acesso às alterações manuais do computador. A V0.1.0 anterior passou pelo Launcher e testes Rust no Windows; o usuário confirmou que a movimentação voltou a funcionar após a correção de network.rs. Movement Polish foi entregue depois, sem confirmação separada de fluidez. A refatoração foi validada no Windows em 02/12/2026: 34 testes Rust, diagnóstico 6/6 e 10 categorias funcionais aprovadas pelo proprietário. Commit exato não informado.

| Área | Estado |
|---|---|
| Launcher único, modos 1/2/3, logs, Guard | Preservados da última base |
| Login, cadastro, sessão, ADM local | Implementados na base; preservados |
| HTTP v1, WS v3, snapshots | Implementados; contratos preservados |
| Game loop, registro de entidades, movimento, colisões | Implementados; reorganizados |
| Mapa | Dimensões lógicas alinhadas às visuais; colisões do cliente derivadas do Rust |
| Canvas, HUD, Ping/FPS, zoom e controles | Preservados; scripts divididos |
| Persistência de posição, autosave, shutdown | Implementados na base; consultas reorganizadas |
| Teste JS com DOM/WebSocket simulados | Executado nesta revisão, aprovado |
| Testes Rust | 34/34 aprovados no Windows |
| PostgreSQL real, navegador real, BAT Windows | Inicialização e conexão SQL aprovadas; homologação funcional 10/10 relatada |
| Character Core e demais sistemas de RPG | Não implementados |

## Dívida técnica restante

- Graphics.js ainda coordena input, câmera e renderização; separar com testes adicionais antes de mudar comportamento. Bundle clássico tem estado compartilhado; ES Modules são evolução futura.
- Servidor simulation/mod.rs ainda concentra loop, entrada, persistência e métricas; player.rs já separa input/snapshot/saída. Modularizar mais somente quando houver necessidade e cobertura de testes.
- Guard ainda é recompilado por abertura; cache seguro não implementado. Configuração técnica ainda distribuída. Rustfmt é executado no modo 2; arquivo do Guard está fora do workspace.
- Mapa de colisão é fonte única Rust para cliente/servidor; arte e restrições SQL ainda requerem sincronização ao expandir mapas.
- Sem client-side prediction por sequência/reconciliation completos, pathfinding, múltiplas regiões, personagens independentes, sprites finais ou WASM. Não há inventário nem combate.
- Teste lógico com 32 jogadores não comprova capacidade de rede/DB. Auditoria de segurança e load test real pendentes. Conta ADM local não equivale a painel ou poderes administrativos.

## Próximo passo

PX-DOC-001 concluída documentalmente; aplicar os arquivos no repositório local. Planejar V0.1.1 Character Core (identidade, criação/seleção, migração não destrutiva de posição). Nenhuma implementação autorizada nesta versão futura. Ver ROADMAP.md e TAREFAS.md.
