window.addEventListener('px-move', event => {
  const {dx,dy} = event.detail;
  if (worldReady && socket?.readyState === WebSocket.OPEN && socket.bufferedAmount < 4096) {
    socket.send(JSON.stringify({type:'move',dx,dy}));
    sentMoves++;
    el('input-debug').textContent = `Entrada enviada: ${dx.toFixed(2)}, ${dy.toFixed(2)}`;
  } else el('input-debug').textContent = 'Entrada aguardando conexão';
});

setInterval(() => { if (worldReady && !document.hidden && performance.now()-lastFrameAt>5000) { worldStatus('Sem atualizações do mundo. Reconectando...'); socket?.close(); } }, 1000);
