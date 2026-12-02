# DESENVOLVIMENTO

## Comandos (raiz do repositório)

```powershell
cargo fmt --all
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p project-x-launcher -p project-x-server --target-dir target
node tests/movement-network-regression.cjs
```

Node é necessário somente para o último comando, não para rodar o jogo. Modo 2 do BAT formata e executa check, test, clippy e build Rust; o teste JavaScript deve ser executado separadamente. Modo 1 realiza build incremental e verificações essenciais. Ao mudar arquivo do cliente, recompile o servidor pois os assets são incorporados.

## Organização de desenvolvimento

Um branch por tarefa, nomes de código em inglês e docs em português. Commit do lockfile quando gerado, sem versionar segredos ou build. Antes de alterar protocolo, consultar os dois lados; antes de alterar mapa, consultar game-core, client e persistence. Antes de mudar banco, criar backup e migração nova, nunca reescrever a antiga.

## Segurança local

A conta administrativa é provisionada pelo modo 3; não registrar senha nem a colocar no prompt. A permissão ADM não possui comandos de gameplay ainda. A senha de cadastro tem requisitos mínimos locais, que devem ser revistos antes de lançamento público. Não compartilhar a pasta logs inteira sem verificar dados sensíveis.

## Requisitos de entrega

Arquivos/diff, versão/commit base, dependências alteradas, testes executados, testes pendentes, efeitos colaterais, instruções de aplicação e handoff. Encaminhar ao Principal as evidências e propostas de atualização de ESTADO_ATUAL e CHANGELOG. Alterações de design também atualizam REGRAS e DECISOES. Não arquivar dados antigos como se fossem a verdade atual.

## Coordenação

Uma tarefa autorizada por vez, com contrato definido antes de mudanças transversais. Backend implementa a autoridade; Frontend integra após contrato estável. Principal consolida handoffs, documentação e aceite. Não modificar o código de outro departamento unilateralmente.
