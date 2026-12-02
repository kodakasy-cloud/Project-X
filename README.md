# Projeto X — V0.1.0.1 | Architecture Refactoring

RPG Sandbox 2D top-down multiplayer medieval. Código-fonte completo, consolidado da V0.1.0 + Unified Launcher + Movimento/ADM + Network Corrigido + Movement Polish. A versão Cargo permanece `0.1.0`; V0.1.0.1 é o identificador documental desta revisão, não uma versão SemVer de quatro números.

**Estado:** homologada para desenvolvimento local em 02/12/2026 (34/34 testes Rust, 6/6 diagnóstico, 10/10 categorias funcionais). Não aprovada para produção pública.

## Comece aqui

- [VISÃO](docs/VISAO.md): identidade e pilares do jogo.
- [ESTADO_ATUAL](docs/ESTADO_ATUAL.md): o que existe, evidências e limitações.
- [ARQUITETURA](docs/ARQUITETURA.md): fluxos, responsabilidades e dependências.
- [ESTRUTURA](docs/ESTRUTURA.md): catálogo dos arquivos reais.
- [REGRAS](docs/REGRAS.md): regras atuais e propostas futuras.
- [ROADMAP](docs/ROADMAP.md): ordem de evolução.
- [DECISÕES](docs/DECISOES.md): registro arquitetural.
- [ORGANIZAÇÃO DE CHATS](docs/ORGANIZACAO_CHATS.md): como trabalhar com IAs sem perder contexto.
- [CONTEXTO PARA CHAT](docs/CONTEXTO_CHAT.md): briefing curto para cada nova conversa.
- [DESENVOLVIMENTO](docs/DESENVOLVIMENTO.md), [DIAGNÓSTICO](docs/DIAGNOSTICO.md) e [VALIDAÇÃO](docs/VALIDACAO.md).

## Instalação no Windows

1. Encerre o servidor anterior com Ctrl+C e aguarde a mensagem de salvamento final. Faça backup do projeto e do PostgreSQL.
2. Extraia este ZIP em **uma nova pasta vazia**, por exemplo `Project X - Refactor`. Não sobreponha a árvore antiga: `web/` e `crates/server/` foram movidos, e os scripts antigos não fazem parte desta versão.
3. Preserve o `Cargo.lock` incluído no pacote completo V0.1.0.1 para manter as versões resolvidas. Os nomes dos pacotes e dependências foram preservados. Não copie `target/`, `logs/`, credenciais ou scripts antigos.
4. Use o Rust estável com edição 2024, Rustfmt e Clippy (ambiente anterior: Rust 1.98.1). O PostgreSQL 19 deve estar em execução como `postgresql-x64-19`, em 127.0.0.1:5432, banco e usuário `project_x`. Use as credenciais existentes. Não recrie o banco.
5. Execute `Iniciar-Projeto-X.bat`; na primeira execução selecione **2** (diagnóstico completo). Informe a senha do PostgreSQL, confirme S. O navegador abre depois da prontidão em http://127.0.0.1:3100.
6. Faça a validação manual de `docs/VALIDACAO.md`. Após aprovar, utilize modo **1** (início rápido) normalmente. A primeira compilação na pasta nova pode ser mais lenta, pois o cache local ainda não existe.

Modo 3 configura a conta administrativa existente pelo terminal, mediante confirmação. Não é necessário executá-lo para uma conta ADM já criada. Use senha forte e não compartilhe credenciais com a IA. Modo 0 encerra o menu. Nunca execute dois servidores sobre o mesmo banco.

Node.js é opcional apenas para testes de regressão JavaScript; não é requisito para iniciar o jogo. Execute `node tests/movement-network-regression.cjs` na raiz se tiver Node instalado.

## Organização

`client/` interface e jogo visual; `server/` aplicação Axum/Tokio; `crates/` regras, protocolo, segurança, persistência e inicialização; `migrations/` histórico SQL; `content/` conteúdo futuro; `docs/` fonte de contexto e decisões. `target/` e `logs/` são gerados localmente.

Servidor exclusivamente local. Não pronto para publicação na internet. A homologação local está registrada em docs/VALIDACAO.md. Repita os testes relevantes após alterações.

## Departamentos

01 — Principal: arquitetura e documentação. 02 — Backend: servidor, domínio, protocolo, persistência, segurança e Launcher. 03 — Frontend: cliente, renderização, interface e controles. Consulte [organização oficial](docs/ORGANIZACAO_CHATS.md).

A próxima versão planejada é V0.1.1 — Character Core; implementação depende de requisitos e autorização.
