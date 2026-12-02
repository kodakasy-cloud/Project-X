# DECISÕES — Registro arquitetural (ADR)

Uma decisão aceita deve registrar data, contexto, escolha, alternativas, consequências e validação. Alterar por nova entrada, não apagar o histórico.

| ID | Decisão | Motivo / consequência |
|---|---|---|
| ADR-001 | Monólito modular Rust com workspace | Menos operação que microserviços para protótipo; domínio puro testável |
| ADR-002 | Axum/Tokio + PostgreSQL/SQLx | Comunicação HTTP/WS e persistência relacional; manter servidor autoritativo |
| ADR-003 | Windows nativo sem Docker | Compatibilidade com ambiente de desenvolvimento; não presumir infraestrutura de produção |
| ADR-004 | Canvas 2D + JS inicialmente | Evitar toolchain Node obrigatória; PixiJS/WASM são possíveis evoluções, não componentes atuais |
| ADR-005 | 20 TPS, 10 Hz, 32 jogadores | Configurações iniciais; medir antes de aumentar |
| ADR-006 | Persistência em lotes a cada 10 s | Evitar SQL a cada tick; risco de perda recente em término forçado |
| ADR-007 | Um BAT, modos separados | Evitar executar testes pesados em cada início; manter Guard e SQL |
| ADR-008 | ADM somente por terminal local | Não expor rota de elevação; credenciais fortes obrigatórias antes de publicação |
| ADR-009 | 2026-12-02: client/ e server/ na raiz | Facilitar localização e divisão de trabalho; nomes dos pacotes Cargo e URLs mantidos |
| ADR-010 | 2026-12-02: bundles JS incorporados pelo servidor | Refatorar fontes sem mudar protocolo ou introduzir Node obrigatório. ES Modules isolados ficam para depois |
| ADR-011 | 2026-12-02: map.rs como fonte de geometria | Eliminar discrepância 2048×2048 vs 1280×896 e listas duplicadas de colisões; manter arte manual e constraints existentes |
| ADR-012 | 2026-12-02: documentação canônica e chats por domínio | Reduzir perda de contexto e conflitos; revisão e integração central |
| ADR-013 | V0.1.0.1 como rótulo documental, Cargo 0.1.0 | Cargo usa SemVer de três componentes; reservar 0.1.1 para Character Core |

ADR-009 a 013 aceitas no escopo da homologação local em 02/12/2026; ADR-012 refinada pela ADR-014 abaixo. Nenhuma delas autoriza mudanças de gameplay sem aprovação.

## Modelo para nova decisão

ID / data / status (proposta, aceita, substituída) / contexto / decisão / alternativas / impactos / testes / arquivos e dependências afetados.

## ADR-014 — Três departamentos

Data: 2026-12-02. Status: aceita pelo proprietário (PX-DOC-001). Contexto: reduzir coordenação entre seis chats. Decisão: 01 Principal, 02 Backend, 03 Frontend; QA por domínio com integração central. Alternativa: manter seis especialistas, rejeitada neste estágio por custo de coordenação. Impacto: apenas organização documental, sem mudanças técnicas. Validação: revisão de consistência dos documentos; aplicação local ainda a cargo do proprietário. Ver ORGANIZACAO_CHATS.md.
