# VALIDAÇÃO — V0.1.0.1

## Evidência desta entrega

A base foi consolidada dos cinco ZIPs reais: Foundation Complete, Unified Launcher, Movimento-ADM, Network Corrigido e Movement Polish, em ordem. A base 0.1.0 tinha 33 testes Rust; adicionamos um teste de assets e geometria (34 esperados). Os testes anteriores foram mantidos, com expectativa de limites da região ajustada ao tamanho navegável real.

Executado no ambiente de entrega: teste `node tests/movement-network-regression.cjs` com DOM, Canvas e WebSocket simulados, incluindo autenticação simulada, welcome/pong, snapshot, WASD, posição autoritativa, stop, supressão de comandos ociosos e verificação visual de rio, ponte, limite e spawn; `node --check` dos nove arquivos JS; análise TOML, verificação de paths de workspace e include_str!, comparação byte a byte das migrações e integridade do ZIP. Não houve compilação Rust (toolchain indisponível), execução no Windows, banco real, navegador real ou teste de carga. Não declarar esses testes como aprovados.

## Checklist de aceite no Windows

- [ ] Executar BAT modo 2: formatação, Cargo check, testes, Clippy, build.
- [ ] Confirmar conexão PostgreSQL, sem recriar dados ou contas.
- [ ] S/N e abertura automática do navegador.
- [ ] HTML, CSS e bundles carregados sem erro no Console; Ctrl+F5.
- [ ] Login e cadastro; conta ADM existente mantém papel; não reprovisionar sem necessidade.
- [ ] FPS e Ping atualizam; painel técnico mostra TPS e frames.
- [ ] WASD/setas, diagonal, clique/toque, soltar teclas, foco, zoom, câmera.
- [ ] Colisões: casas, fonte, rio, ponte, limites do mapa.
- [ ] Duas contas em perfis separados se veem; mesma conta não duplica entidade.
- [ ] Posição recuperada após reconexão e reinício; autosave após 10 s.
- [ ] Ctrl+C e salvamento final; Guard bloqueia segunda instância.
- [ ] Executar `node tests/movement-network-regression.cjs` se Node estiver disponível.

Após aprovação, registrar data, versão/commit, ambiente, resultados reais e pendências em ESTADO_ATUAL e HANDOFF. A capacidade de 32 jogadores precisa de teste de carga real separado.
