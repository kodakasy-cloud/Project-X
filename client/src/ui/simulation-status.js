// Simulation is server-side. The client only reads a diagnostic snapshot.
async function updateSimulation() {
  const clear = () => {
    el('simulation-tps').textContent = '— TPS';
    el('simulation-tick').textContent = '—';
    el('simulation-regions').textContent = '—';
    el('simulation-entities').textContent = '—';
  };
  try {
    if (document.hidden || el('game').hidden || !el('technical-details').open) {
      clear();
      return;
    }
    const response = await fetch('/api/v1/simulation', {cache:'no-store', signal:AbortSignal.timeout(5000)});
    if (!response.ok) throw new Error('Simulation unavailable');
    const data = await response.json();
    if (!Number.isSafeInteger(data.tick) || data.tick < 0 || !Number.isInteger(data.target_tps) || data.target_tps <= 0 || !Number.isInteger(data.region_count) || data.region_count < 0 || !Number.isSafeInteger(data.entity_count) || data.entity_count < 0) throw new Error('Invalid snapshot');
    el('simulation-tps').textContent = Number.isFinite(data.observed_tps) && data.observed_tps >= 0 ? `${data.observed_tps.toFixed(1)} / ${data.target_tps} TPS` : `— / ${data.target_tps} TPS`;
    el('simulation-tick').textContent = data.tick.toLocaleString('pt-BR');
    el('simulation-regions').textContent = String(data.region_count);
    el('simulation-entities').textContent = String(data.entity_count);
  } catch { clear(); }
  finally { setTimeout(updateSimulation, 2000); }
}
updateSimulation();
