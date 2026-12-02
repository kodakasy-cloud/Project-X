async function update() {
  try {
    const response = await fetch('/api/v1/world', { cache: 'no-store', signal: AbortSignal.timeout(5000) });
    if (!response.ok) throw new Error('HTTP error');
    const data = await response.json();
    if (data.api_version !== 1 || !Number.isInteger(data.second_of_day) || data.second_of_day < 0 || data.second_of_day >= 86400) throw new Error('Invalid protocol');
    const pad = n => String(n).padStart(2, '0');
    el('clock').textContent = `${pad(Math.floor(data.second_of_day / 3600))}:${pad(Math.floor(data.second_of_day / 60) % 60)}`;
    el('day').textContent = `Dia ${data.day} · tempo 24×`;
    el('version').textContent = data.version;
    el('status').textContent = 'Servidor conectado';
    try {
      const ready = await fetch('/api/v1/ready', {cache: 'no-store', signal: AbortSignal.timeout(5000)});
      el('database').textContent = ready.ok ? 'Conectado' : 'Indisponível';
    } catch { el('database').textContent = 'Indisponível'; }
  } catch {
    el('status').textContent = 'Servidor indisponível';
    el('clock').textContent = '--:--';
    el('day').textContent = 'Sem sincronização';
    el('version').textContent = '—';
    el('database').textContent = '—';
  } finally { setTimeout(update, document.hidden ? 15000 : 2000); }
}
update();
