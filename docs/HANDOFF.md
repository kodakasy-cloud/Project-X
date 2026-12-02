# HANDOFF — PX-010-R1

Base: V0.1.0 Foundation Complete + Unified Launcher + Movimento/ADM + Network Corrigido + Movement Polish. Reconstruída a partir dos ZIPs; não há acesso às alterações manuais do Windows nem commit Git conhecido. Entrega: V0.1.0.1, Cargo 0.1.0.

Responsável: coordenação/arquitetura. Objetivo: reorganizar código e documentação, preservar funcionalidades, alinhar geometria de mapa e permitir trabalho por chats. Estado: homologada localmente em 02/12/2026.

Alterações: `web/` → `client/`; `crates/server/` → `server/`; separação de fontes JS, assets HTTP, loop WS, operações de Player, repositórios SQL, contratos, geometria e middleware. Migrações 0001–0004 preservadas. Scripts antigos removidos do novo pacote; um BAT continua na raiz. Mapa lógico agora 1280×896, colisão visual recebe os retângulos do Rust. Consulte CHANGELOG.md, ESTRUTURA.md e DECISOES.md.

Validação: Node regression executado com DOM e WebSocket simulados; sintaxe e verificações estáticas de paths/migrações (ver VALIDACAO.md). Posteriormente, Rust 34/34, Clippy, build Windows, diagnóstico 6/6, conexão SQL e 10/10 categorias funcionais foram aprovados conforme log e relato do proprietário.

Próximo passo: aplicar PX-DOC-001 e planejar Character Core; implementação depende de autorização.

## PX-DOC-001 — Consolidação documental

Base: V0.1.0.1 (Cargo 0.1.0), Project X(6).rar, commit desconhecido. Departamento 01. Autorizada pelo proprietário. Estado: pacote documental entregue, aplicação local pendente.

Objetivo: registrar homologação e três departamentos, preservar histórico e código. Arquivos lidos: README, AGENTS, CHANGELOG e docs/ do pacote. Alterações: somente Markdown; ver CHANGELOG, ADR-014 e TAREFAS. Sem contratos, migrações ou dependências alterados. Verificação: revisão de referências antigas, comparação com base e integridade do ZIP. Testes Rust/JS não reexecutados nesta tarefa; resultados anteriores em VALIDACAO.md. Riscos: commit local não informado, carga e segurança pendentes. Próximo passo: aplicar documentos e aprovar planejamento PX-011-01; sem implementação de Character Core ainda.
