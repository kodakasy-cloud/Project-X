# ESTADO ATUAL — V0.1.0.1 (candidato a validação)

Última revisão documental: 2026-12-02. Base reconstruída dos pacotes entregues, sem acesso às alterações manuais do computador. A V0.1.0 anterior passou pelo Launcher e testes Rust no Windows; o usuário confirmou que a movimentação voltou a funcionar após a correção de network.rs. Movement Polish foi entregue depois, sem confirmação separada de fluidez. Esta reorganização é uma nova entrega, ainda não validada no Windows.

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
| Testes Rust | 33 anteriores preservados + 1 novo de rotas/assets; execução pendente |
| PostgreSQL real, navegador real, BAT Windows | Validação da revisão pendente |
| Character Core e demais sistemas de RPG | Não implementados |

## Dívida técnica restante

- Graphics.js ainda coordena input, câmera e renderização; separar com testes adicionais antes de mudar comportamento. Bundle clássico tem estado compartilhado; ES Modules são evolução futura.
- Servidor simulation/mod.rs ainda concentra loop, entrada, persistência e métricas; player.rs já separa input/snapshot/saída. Modularizar mais somente quando houver necessidade e cobertura de testes.
- Guard ainda é recompilado por abertura; cache seguro não implementado. Configuração técnica ainda distribuída. Rustfmt é executado no modo 2; arquivo do Guard está fora do workspace.
- Mapa de colisão é fonte única Rust para cliente/servidor; arte e restrições SQL ainda requerem sincronização ao expandir mapas.
- Sem client-side prediction por sequência/reconciliation completos, pathfinding, múltiplas regiões, personagens independentes, sprites finais ou WASM. Não há inventário nem combate.
- Teste lógico com 32 jogadores não comprova capacidade de rede/DB. Auditoria de segurança e load test real pendentes. Conta ADM local não equivale a painel ou poderes administrativos.

## Próximo passo

1. Aprovar checklist em VALIDACAO.md no Windows, principalmente rotas de assets, movimento, colisões, duas contas, persistência, shutdown.
2. Registrar resultados reais aqui e na sessão de trabalho. Corrigir falhas sem introduzir gameplay novo.
3. Se aprovado, iniciar V0.1.1 Character Core conforme ROADMAP.md. Definir as regras de criação antes de mudar schema.
