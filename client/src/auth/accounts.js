const accountForm = el('account-form');
const accountStatus = el('account-status');
const logout = el('logout');
let mode = 'login';
function setMode(next) {
  mode = next;
  const register = mode === 'register';
  el('form-title').textContent = register ? 'Criar conta' : 'Entrar';
  el('submit-account').textContent = register ? 'Criar conta' : 'Entrar';
  el('switch-mode').textContent = register ? 'Já tenho conta' : 'Criar conta';
  el('password-help').hidden = !register;
  el('password').autocomplete = register ? 'new-password' : 'current-password';
  el('password').value = '';
}
el('switch-mode').addEventListener('click', () => { setMode(mode === 'login' ? 'register' : 'login'); accountStatus.textContent = ''; });
async function accountRequest(path, body) {
  return fetch('/api/v1/accounts/' + path, {
    method: 'POST', headers: {'Content-Type': 'application/json', 'X-Project-X-Request': '1'},
    body: JSON.stringify(body), signal: AbortSignal.timeout(15000)
  });
}
async function refreshAccount() {
  const response = await fetch('/api/v1/accounts/me', {signal: AbortSignal.timeout(5000)});
  const account = response.ok ? await response.json() : null;
  el('guest').hidden = response.ok;
  el('game').hidden = !response.ok;
  if (account) { el('player-name').textContent = account.username + (account.role === 'admin' ? ' · ADM' : ''); el('world-view').focus({preventScroll:true}); }
  setNetworkAccount(response.ok);
  if (response.ok) return; 
  accountStatus.textContent = response.status === 503 ? 'Banco indisponível. Configure PostgreSQL.' : response.status === 401 ? 'Entre ou crie uma conta.' : 'Falha ao verificar sessão.';
}
accountForm.addEventListener('submit', async event => {
  event.preventDefault();
  const action = mode;
  const password = el('password').value;
  if (action === 'register' && (Array.from(password).length < 8 || new TextEncoder().encode(password).length > 256 || !/[A-Z]/.test(password) || !/[a-z]/.test(password) || !/[0-9]/.test(password) || !Array.from(password).some(c => { const n=c.charCodeAt(0); return (n>=33&&n<=47)||(n>=58&&n<=64)||(n>=91&&n<=96)||(n>=123&&n<=126); }))) { accountStatus.textContent = 'Use 8 caracteres ou mais, com maiúscula, minúscula, número e símbolo.'; return; }
  const buttons = Array.from(accountForm.querySelectorAll('button'));
  buttons.forEach(button => button.disabled = true);
  try {
    const response = await accountRequest(action, {username: el('username').value, password: el('password').value});
    if (response.ok && action === 'register') { setMode('login'); accountStatus.textContent = 'Conta criada. Entre com suas credenciais.'; }
    else if (response.ok) await refreshAccount();
    else accountStatus.textContent = ({400:'Dados inválidos. Confira usuário e requisitos da senha.',401:'Credenciais inválidas.',409:'Nome de usuário indisponível.',429:'Limite temporário atingido.',503:'Banco indisponível.'})[response.status] || 'Operação não concluída.';
  } catch { accountStatus.textContent = 'Falha de comunicação.'; }
  finally { el('password').value = ''; buttons.forEach(button => button.disabled = false); }
});
logout.addEventListener('click', async () => {
  logout.disabled = true;
  try { if (!(await accountRequest('logout', {})).ok) throw new Error(); await refreshAccount(); }
  catch { el('game-status').textContent = 'Não foi possível encerrar a sessão.'; }
  finally { logout.disabled = false; }
});
