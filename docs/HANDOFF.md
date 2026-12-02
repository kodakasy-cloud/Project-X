# HANDOFF — PX-010-R1

Base: V0.1.0 Foundation Complete + Unified Launcher + Movimento/ADM + Network Corrigido + Movement Polish. Reconstruída a partir dos ZIPs; não há acesso às alterações manuais do Windows nem commit Git conhecido. Entrega: V0.1.0.1, Cargo 0.1.0.

Responsável: coordenação/arquitetura. Objetivo: reorganizar código e documentação, preservar funcionalidades, alinhar geometria de mapa e permitir trabalho por chats. Estado: candidato a validação.

Alterações: `web/` → `client/`; `crates/server/` → `server/`; separação de fontes JS, assets HTTP, loop WS, operações de Player, repositórios SQL, contratos, geometria e middleware. Migrações 0001–0004 preservadas. Scripts antigos removidos do novo pacote; um BAT continua na raiz. Mapa lógico agora 1280×896, colisão visual recebe os retângulos do Rust. Consulte CHANGELOG.md, ESTRUTURA.md e DECISOES.md.

Validação: Node regression executado com DOM e WebSocket simulados; sintaxe e verificações estáticas de paths/migrações (ver VALIDACAO.md). Rust/Clippy/BAT/SQL/navegador real ainda pendentes.

Próximo passo: instalar em pasta limpa, copiar Cargo.lock se existir, executar modo 2 e concluir checklist manual. Registrar logs reais e resultados. Não avançar para Character Core até aceitar essa revisão.
