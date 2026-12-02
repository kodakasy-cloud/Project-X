let socket = null;
let retry = null;
let heartbeat = null;
let accountOnline = false;
let delay = 1000;
let nonce = 0;
let pending = null;
let worldReady = false;
let sentMoves = 0;
let receivedFrames = 0;
let lastFrameAt = 0;
function worldStatus(text) { el('game-status').textContent = text; }
function showLatency(ms = null) {
  const label = el('latency');
  label.textContent = ms === null ? '— ms' : `${Math.round(ms)} ms`;
  label.dataset.quality = ms === null ? 'offline' : ms < 80 ? 'good' : ms < 150 ? 'fair' : 'poor';
  label.title = ms === null ? 'Sem medição de conexão ao servidor' : 'Latência de ida e volta ao servidor (WebSocket)';
}
function stopNetwork() {
  clearTimeout(retry); clearInterval(heartbeat);
  const old = socket; socket = null;
  if (old) old.close();
  pending = null;
  worldReady = false;
  sentMoves = 0; receivedFrames = 0; lastFrameAt = 0;
  el('movement-debug').textContent = 'Aguardando mundo';
  window.dispatchEvent(new Event("px-world-reset"));
  el("players-online").textContent = "— online";
}
function setNetworkAccount(active) {
  accountOnline = active;
  if (!active) {
    stopNetwork();
    el('network-status').textContent = 'Entre na sua conta para conectar.';
    showLatency();
  } else if (!socket) { clearTimeout(retry); connectNetwork(); }
}
function connectNetwork() {
  if (!accountOnline || socket) return;
  showLatency();
  const ws = new WebSocket(`${location.protocol === 'https:' ? 'wss:' : 'ws:'}//${location.host}/api/v1/network`);
  socket = ws;
  el('network-status').textContent = 'Conectando...';
  worldStatus('Conectando ao mundo...');
  function ping() {
    if (socket !== ws || ws.readyState !== WebSocket.OPEN) return;
    if (pending) { showLatency(); ws.close(); return; }
    nonce = (nonce + 1) >>> 0;
    pending = {nonce, time: performance.now()};
    ws.send(JSON.stringify({type:'ping', nonce}));
  }
  ws.onmessage = event => {
    if (socket !== ws) return;
    try {
      const data = JSON.parse(event.data);
      if (data.type === 'welcome' && data.protocol === 3) {
        delay = 1000;
        el('network-status').textContent = 'WebSocket autenticado';
        ping(); clearInterval(heartbeat); heartbeat = setInterval(ping, 5000);
      } else if (data.type === 'world_frame') {
        if (Number.isFinite(data.x) && Number.isFinite(data.y) && Array.isArray(data.entities)) {
          receivedFrames++; lastFrameAt = performance.now();
          el('movement-debug').textContent = `X ${data.x.toFixed(1)} · Y ${data.y.toFixed(1)} · tick ${data.tick} · frames ${receivedFrames} · comandos ${sentMoves}`;
          if (!worldReady) { worldReady = true; worldStatus(''); }
          el('players-online').textContent = `${1 + data.entities.filter(e=>e.kind==='player').length} online na região`;
          window.dispatchEvent(new CustomEvent('px-world-frame', {detail:data}));
        }
      } else if (data.type === 'pong' && pending && data.nonce === pending.nonce) {
        showLatency(performance.now() - pending.time);
        pending = null;
      } else { console.warn('[PX] Mensagem inesperada', data.type); ws.close(); }
    } catch (error) { console.error('[PX] Falha no processamento da rede', error); ws.close(); }
  };
  ws.onerror = () => console.warn('[PX] WebSocket falhou; consulte Network > WS');
  ws.onclose = event => {
    console.info('[PX] WebSocket encerrado', event.code, event.reason);
    if (socket !== ws) return;
    stopNetwork();
    el('network-status').textContent = 'Desconectado — tentando novamente';
    worldStatus('Conexão com o mundo interrompida. Reconectando...');
    showLatency();
    if (accountOnline) {
      retry = setTimeout(async () => {
        try { await refreshAccount(); } catch { if (accountOnline) connectNetwork(); }
      }, delay);
      delay = Math.min(delay * 2, 30000);
    }
  };
}
refreshAccount().catch(() => { accountStatus.textContent = 'Falha de comunicação.'; });

window.addEventListener('offline', () => { showLatency(); if (socket) socket.close(); });
document.addEventListener('visibilitychange', () => { if (document.hidden) showLatency(); });
