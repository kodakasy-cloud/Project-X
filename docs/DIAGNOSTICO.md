# DIAGNÓSTICO — localizar erros rapidamente

| Sintoma | Ver primeiro | Departamento |
|---|---|---|
| BAT abre e fecha, processo duplicado, access denied | logs/build-*.log; janela antiga, Guard, caminho/PID | 02 |
| Compilação / Clippy | arquivo e linha no log de build; não desativar lint | Dono do arquivo; 01 coordena se transversal |
| PostgreSQL não responde | logs/launcher-*.log, logs/server-*.log; serviço, porta e senha local | 02 |
| Login/cadastro não funciona | status HTTP, server/src/auth/, persistence, Console | 02 + 03 |
| Página branca/JS/CSS não carrega | F12 Console/Network; GET /, /app.js, /graphics.js, CSS; assets.rs | 03 + 02 |
| Player não aparece | status WebSocket e frames; Network > WS; logs/server | 02 + 03 |
| Player aparece mas não anda | posição X/Y, comandos enviados, frames recebidos, teste WASD | 03 + 02 |
| Player atravessa obstáculo | world/map.rs + desenho em terrain.js, walkable/advance | 02 + 03 |
| FPS baixo | Canvas, aba visível, renderização; não confundir com TPS/Ping | 03 |
| Ping alto | latência WS, rede/servidor; não confundir com FPS | 02 + 03 |
| Posição não salva | logs/server, transação/autosave, constraints, shutdown | 02 |

## Movimento: teste de isolamento

Abra informações técnicas, mantenha D por dois segundos. Se comandos não aumentarem, verificar input/foco no cliente. Se comandos aumentarem mas X/Y não mudar fora de obstáculos, verificar WS, simulação e logs. Se X/Y mudar mas imagem ficar parada, verificar renderização/câmera. Se frames pararem, diagnosticar conexão antes de mudar movimento. Recompile o servidor após alteração JS, depois Ctrl+F5.

## Logs

`build-*.log`: etapas Cargo. `launcher-*.log`: verificações e SQL sem senha. `server-*.log`: execução, falhas e eventos de rede. Enviar somente trecho relevante e arquivo fonte atual, com versão. Não enviar cookies, senhas, URLs com credenciais nem dump do banco. Não desative antivírus, políticas de execução ou proteções para contornar um arquivo bloqueado. Prefira encerramento normal; forçado pode perder estado em memória.
