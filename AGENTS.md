# Instruções para colaboradores e IAs

1. Leia `docs/CONTEXTO_CHAT.md`, `docs/ESTADO_ATUAL.md`, `docs/ARQUITETURA.md`, `docs/ESTRUTURA.md`, `docs/REGRAS.md`, `docs/ROADMAP.md` e `docs/DECISOES.md` antes de alterar o projeto. O código é a fonte da implementação; docs distinguem planejado de existente. Se houver divergência, sinalize.
2. Trabalhe na tarefa e área autorizadas, com versão/commit explícitos. Inspecione os arquivos reais, explique o impacto e preserve compatibilidade. Não crie módulos vazios nem altere requisitos sem justificativa.
3. Rust autoritativo; cliente apenas captura comandos, apresenta estado e prevê visualmente. Nunca confie na posição final informada pelo cliente. Evite SQL sob mutex síncrono e operações bloqueantes no runtime.
4. Não altere migrações aplicadas nem descarte dados. Não exponha credenciais, sessões, URLs com senha ou hashes. Não crie rotas públicas de ADM. Mantenha loopback até aprovação de produção.
5. Preserve um único BAT, modo rápido e diagnóstico completo, confirmação, proteção contra instâncias e abertura do navegador. Não mate processos sem autorização. Não desative Clippy ou segurança para resolver erros.
6. Execute testes relevantes; reporte comandos, resultados reais, testes não executados e limitações. Não confunda teste simulado com produção. Não declarar tarefa pronta sem evidência.
7. Atualize documentação e CHANGELOG. Ao terminar, forneça a ficha de handoff descrita em ORGANIZACAO_CHATS.md. Não use a memória do chat como fonte única.
