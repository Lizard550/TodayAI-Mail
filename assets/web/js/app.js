const $ = (sel, root = document) => root.querySelector(sel);
const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));

const D = {
  'Mail': 'Email',
  'Account': 'Akun',
  'Docs': 'Dokumentasi',
  'Logs': 'Log',
  'Settings': 'Pengaturan',
  'admin panel': 'panel admin',
  'Not connected': 'Belum terhubung',
  'Connected': 'Terhubung',
  'Search': 'Cari',
  'Connect Today account': 'Hubungkan akun Today',
  'Disconnect': 'Putuskan',
  'Send code': 'Kirim kode',
  'Verify': 'Verifikasi',
  'Close': 'Tutup',
  'Refresh': 'Muat ulang',
  'Clear': 'Hapus',
  'Theme': 'Tema',
  'Language': 'Bahasa',
  'Dark': 'Gelap',
  'Light': 'Terang',
  'Search and open Gmail through the connected Today account': 'Cari dan buka Gmail lewat akun Today yang terhubung',
  'Filter by sender': 'Filter pengirim',
  'Filter by recipient': 'Filter penerima',
  'Subject contains': 'Subjek mengandung',
  'Limit': 'Batas',
  'From': 'Dari',
  'To': 'Ke',
  'Subject': 'Subjek',
  'Date': 'Tanggal',
  'Body': 'Isi',
  'Attachments': 'Lampiran',
  'Truncated': 'Terpotong',
  'No emails found': 'Tidak ada email ditemukan',
  'Select an email': 'Pilih satu email',
  'Logs': 'Log',
  'Settings': 'Pengaturan',
  'Session': 'Sesi',
  'About': 'Tentang',
  'Version': 'Versi',
  'Connected account': 'Akun terhubung',
  'Not connected yet': 'Belum terhubung',
  'No logs yet': 'Belum ada log',
  'Run': 'Jalankan',
  'Response': 'Respons',
  'Copy': 'Salin',
  'Model': 'Model',
  'Active model': 'Model aktif'
};

const state = {
  view: 'mail',
  session: { connected: false, email: '', tunnel: null },
  lang: localStorage.getItem('tg.lang') || 'en',
  theme: localStorage.getItem('tg.theme') || 'dark',
  messages: [],
  selected: null,
  lastList: null,
  logs: [],
  settings: null,
  models: [],
  selectedModel: ''
};

function t(text) {
  return state.lang === 'id' ? (D[text] || text) : text;
}

function esc(value) {
  return String(value == null ? '' : value)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
}

function toast(message, kind) {
  const el = $('#toast');
  el.textContent = message;
  el.className = 'toast ' + (kind || '');
  el.classList.remove('hidden');
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => el.classList.add('hidden'), 3200);
}

async function api(path, method, body) {
  const options = { method: method || 'GET', headers: {} };
  if (body !== undefined) {
    options.headers['content-type'] = 'application/json';
    options.body = JSON.stringify(body);
  }
  const response = await fetch(path, options);
  const text = await response.text();
  let data = null;
  try { data = JSON.parse(text); } catch (err) { data = { ok: false, error: 'bad_response', detail: text }; }
  if (!response.ok || data.ok === false) {
    const error = new Error((data && (data.detail || data.error)) || ('HTTP ' + response.status));
    error.status = response.status;
    error.payload = data;
    throw error;
  }
  return data;
}

function applyTheme() {
  document.documentElement.setAttribute('data-theme', state.theme);
  const button = $('#theme-btn');
  if (button) button.textContent = state.theme === 'dark' ? t('Light') : t('Dark');
}

function applyLang() {
  localStorage.setItem('tg.lang', state.lang);
  const button = $('#lang-btn');
  if (button) button.textContent = state.lang === 'en' ? 'ID' : 'EN';
  applyTheme();
  renderNav();
  renderStatus();
  renderView();
}

function renderNav() {
  $$('#nav .nav-item').forEach((btn) => {
    btn.textContent = t(btn.dataset.labelEn || btn.textContent);
    btn.dataset.labelEn = btn.dataset.labelEn || btn.textContent;
    btn.classList.toggle('active', btn.dataset.view === state.view);
  });
  const titles = {
    mail: ['Mail', 'Search and open Gmail through the connected Today account'],
    account: ['Account', 'Connect the one Today account used for Gmail'],
    docs: ['Docs', 'REST endpoints with runnable examples'],
    logs: ['Logs', 'Recent panel and API activity'],
    settings: ['Settings', 'Appearance, runtime config and tunnel']
  };
  const pair = titles[state.view];
  $('#view-title').textContent = t(pair[0]);
  $('#view-sub').textContent = t(pair[1]) || pair[1];
}

function renderStatus() {
  const dot = $('#status-dot');
  const text = $('#status-text');
  if (state.session.connected) {
    dot.className = 'dot on';
    text.textContent = state.session.email || t('Connected');
  } else {
    dot.className = 'dot off';
    text.textContent = t('Not connected');
  }
}

async function refreshSession() {
  const data = await api('/api/session');
  state.session = data;
  renderStatus();
}

async function refreshModels() {
  try {
    const data = await api('/api/models');
    state.models = data.models || [];
    state.selectedModel = data.selected || '';
  } catch (err) {}
}

function modelOptions() {
  const list = state.models.length ? state.models : [state.selectedModel].filter(Boolean);
  return list.map((id) => '<option value="' + esc(id) + '"' + (id === state.selectedModel ? ' selected' : '') + '>' + esc(id) + '</option>').join('');
}

async function pickModel(value) {
  try {
    const data = await api('/api/model', 'POST', { model: value });
    state.selectedModel = data.selected || value;
    toast('Model set to ' + state.selectedModel, 'ok');
  } catch (err) {
    toast(err.message, 'err');
  }
}

function showModal(title, html) {
  $('#modal-title').textContent = title;
  $('#modal-body').innerHTML = html;
  $('#modal').classList.remove('hidden');
}

function hideModal() {
  $('#modal').classList.add('hidden');
}

function openConnectModal() {
  showModal(t('Connect Today account'),
    '<div class="field"><label>Email</label><input id="login-email" type="email" placeholder="name@example.com" autocomplete="email"></div>' +
    '<div class="row" style="margin-top:14px"><button id="login-send" class="btn">' + esc(t('Send code')) + '</button><span class="muted">OTP is sent by Today</span></div>' +
    '<div id="login-step2" class="hidden" style="margin-top:16px">' +
      '<div class="field"><label>Code</label><input id="login-code" type="text" inputmode="numeric" placeholder="123456"></div>' +
      '<div class="row" style="margin-top:12px"><button id="login-verify" class="btn">' + esc(t('Verify')) + '</button></div>' +
    '</div>' +
    '<div id="login-msg" class="muted" style="margin-top:12px"></div>');
  $('#login-send').onclick = sendOtp;
  $('#login-code').onkeydown = (ev) => { if (ev.key === 'Enter') verifyOtp(); };
}

async function sendOtp() {
  const email = $('#login-email').value.trim();
  if (!email || !email.includes('@')) { toast('That email looks incomplete', 'err'); return; }
  try {
    $('#login-send').disabled = true;
    await api('/api/login/otp', 'POST', { email });
    $('#login-step2').classList.remove('hidden');
    $('#login-msg').textContent = 'Code sent to ' + email;
    $('#login-code').focus();
  } catch (err) {
    toast(err.message, 'err');
  } finally {
    $('#login-send').disabled = false;
  }
}

async function verifyOtp() {
  const email = $('#login-email').value.trim();
  const code = $('#login-code').value.trim();
  if (!code) { toast('Enter the code from the email', 'err'); return; }
  try {
    $('#login-verify').disabled = true;
    await api('/api/login/verify', 'POST', { email, code });
    hideModal();
    await refreshSession();
    await refreshModels();
    toast('Today account connected as ' + email, 'ok');
    renderView();
  } catch (err) {
    toast(err.message, 'err');
    $('#login-msg').textContent = err.message;
  } finally {
    const button = $('#login-verify');
    if (button) button.disabled = false;
  }
}

function viewAccount() {
  const s = state.session;
  const html =
    '<div class="panel"><div class="panel-head"><span class="ph-title">' + esc(t('Session')) + '</span>' +
      (s.connected ? '<span class="badge ok">' + esc(t('Connected')) + '</span>' : '<span class="badge warn">' + esc(t('Not connected yet')) + '</span>') +
    '</div>' +
    '<div class="kv"><div class="k">' + esc(t('Connected account')) + '</div><div>' + esc(s.email || '-') + '</div>' +
      '<div class="k">' + esc(t('Tunnel')) + '</div><div>' + (s.tunnel ? '<a href="' + esc(s.tunnel.url) + '" target="_blank" rel="noreferrer">' + esc(s.tunnel.url) + '</a>' : '-') + '</div></div>' +
    '<div class="hr"></div>' +
    '<div class="row">' +
      (s.connected
        ? '<button id="btn-disconnect" class="btn danger">' + esc(t('Disconnect')) + '</button>'
        : '<button id="btn-connect" class="btn">' + esc(t('Connect Today account')) + '</button>') +
      '<span class="muted">Single Today account, session stored in database/login-state.json</span>' +
    '</div>' +
    '<p class="muted" style="margin:14px 0 0">Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.</p>' +
  '</div>';
  $('#view').innerHTML = html;
  const connect = $('#btn-connect');
  if (connect) connect.onclick = openConnectModal;
  const disconnect = $('#btn-disconnect');
  if (disconnect) disconnect.onclick = async () => {
    if (!confirm('Disconnect the saved Today session?')) return;
    try {
      await api('/api/logout', 'POST', {});
      await refreshSession();
      toast('Today session removed', 'ok');
      renderView();
    } catch (err) { toast(err.message, 'err'); }
  };
}

function mailRow(item) {
  const active = state.selected && state.selected.id === item.id ? ' style="border-color: var(--accent, #0a84ff)"' : '';
  return '<button class="mailrow' + (item.unread ? ' unread' : '') + '" data-id="' + esc(item.id) + '"' + active + '>' +
    '<div class="top"><span class="from">' + esc(item.from || '(unknown)') + '</span><span class="date">' + esc(item.date || '') + '</span></div>' +
    '<div class="subject">' + esc(item.subject || '(no subject)') + '</div>' +
    '<div class="snippet">' + esc(item.snippet || '') + '</div>' +
  '</button>';
}

function viewMail() {
  const html =
    '<div class="panel" style="margin-bottom:16px">' +
      '<div class="field" style="margin-bottom:12px"><label>' + esc(t('Model')) + '</label><div class="row" style="flex-wrap:nowrap"><select id="mail-model" style="flex:1">' + modelOptions() + '</select></div></div>' +
      '<form id="mail-form" class="grid4">' +
        '<div class="field"><label>' + esc(t('From')) + '</label><input name="from" placeholder="' + esc(t('Filter by sender')) + '"></div>' +
        '<div class="field"><label>' + esc(t('To')) + '</label><input name="to" placeholder="' + esc(t('Filter by recipient')) + '"></div>' +
        '<div class="field"><label>' + esc(t('Subject')) + '</label><input name="subject" placeholder="' + esc(t('Subject contains')) + '"></div>' +
        '<div class="field"><label>' + esc(t('Limit')) + '</label><div class="row" style="flex-wrap:nowrap"><input name="limit" type="number" min="1" max="25" value="10" style="width:100%"><button class="btn" type="submit">' + esc(t('Search')) + '</button></div></div>' +
      '</form>' +
    '</div>' +
    '<div class="mail-grid">' +
      '<div class="panel"><div class="panel-head"><span class="ph-title">Messages</span><span id="mail-count" class="badge">0</span></div><div id="maillist" class="maillist"><div class="muted">' + esc(t('No emails found')) + '</div></div></div>' +
      '<div class="panel" id="maildetail"><div class="muted">' + esc(t('Select an email')) + '</div></div>' +
    '</div>';
  $('#view').innerHTML = html;
  const modelSelect = $('#mail-model');
  if (modelSelect) modelSelect.onchange = async (ev) => { await pickModel(ev.target.value); };
  $('#mail-form').onsubmit = async (ev) => {
    ev.preventDefault();
    const form = new FormData(ev.target);
    const body = {};
    for (const key of ['from', 'to', 'subject']) {
      const value = (form.get(key) || '').toString().trim();
      if (value) body[key] = value;
    }
    body.limit = Number(form.get('limit') || 10);
    try {
      const load = $('#mail-count');
      load.textContent = '...';
      const data = await api('/api/mail/list', 'POST', body);
      state.messages = data.messages || [];
      state.lastList = data;
      state.selected = null;
      renderMailList();
    } catch (err) {
      $('#mail-count').textContent = '0';
      toast(err.message, 'err');
    }
  };
}

function renderMailList() {
  const count = $('#mail-count');
  if (count) count.textContent = String(state.messages.length);
  const box = $('#maillist');
  if (!box) return;
  if (!state.messages.length) {
    box.innerHTML = '<div class="muted">' + esc(t('No emails found')) + '</div>';
    return;
  }
  box.innerHTML = state.messages.map(mailRow).join('');
  $$('.mailrow', box).forEach((btn) => {
    btn.onclick = () => loadMail(btn.dataset.id);
  });
}

async function loadMail(id) {
  const detail = $('#maildetail');
  detail.innerHTML = '<div class="muted">Loading...</div>';
  try {
    const data = await api('/api/mail/get', 'POST', { id });
    state.selected = data.message;
    renderMailList();
    renderDetail();
  } catch (err) {
    detail.innerHTML = '<div class="muted">' + esc(err.message) + '</div>';
  }
}

function renderDetail() {
  const mail = state.selected;
  const detail = $('#maildetail');
  if (!mail) { detail.innerHTML = '<div class="muted">' + esc(t('Select an email')) + '</div>'; return; }
  detail.innerHTML =
    '<div class="panel-head"><span class="ph-title">' + esc(mail.subject || '(no subject)') + '</span>' +
      (mail.truncated ? '<span class="badge warn">' + esc(t('Truncated')) + '</span>' : '<span class="badge ok">full</span>') +
    '</div>' +
    '<div class="kv">' +
      '<div class="k">' + esc(t('From')) + '</div><div>' + esc(mail.from) + '</div>' +
      '<div class="k">' + esc(t('To')) + '</div><div>' + esc(mail.to) + '</div>' +
      (mail.cc ? '<div class="k">Cc</div><div>' + esc(mail.cc) + '</div>' : '') +
      '<div class="k">' + esc(t('Date')) + '</div><div>' + esc(mail.date) + '</div>' +
      '<div class="k">' + esc(t('Attachments')) + '</div><div>' + esc((mail.attachments || []).join(', ') || '-') + '</div>' +
    '</div>' +
    '<div class="detail-body">' + esc(mail.body_text || '') + '</div>';
}

function runnableDocs() {
  const examples = [
    {
      id: 'doc-session', method: 'GET', path: '/api/session',
      title: 'Session status', body: '',
      note: 'Shows whether one Today account is connected and the active tunnel link.'
    },
    {
      id: 'doc-list', method: 'POST', path: '/api/mail/list',
      title: 'List emails', body: '{\n  "from": "",\n  "to": "",\n  "subject": "",\n  "limit": 10\n}',
      note: 'Returns metadata only. Filters are optional. limit is clamped to 25.'
    },
    {
      id: 'doc-get', method: 'POST', path: '/api/mail/get',
      title: 'Get one full email', body: '{\n  "id": ""\n}',
      note: 'One email per call. Use an id from list, or pass from, to, subject and date directly.'
    }
  ];
  return examples.map((item) =>
    '<div class="panel" style="margin-top:16px">' +
      '<div class="panel-head"><span class="ph-title"><span class="m ' + (item.method === 'GET' ? 'get' : 'post') + '">' + item.method + '</span> <span class="mono">' + item.path + '</span></span>' +
      '<span class="muted">' + esc(item.title) + '</span></div>' +
      '<div class="muted" style="margin-bottom:10px">' + esc(item.note) + '</div>' +
      (item.method === 'POST'
        ? '<div class="field"><label>Request JSON</label><textarea id="' + item.id + '-body">' + esc(item.body) + '</textarea></div>'
        : '') +
      '<div class="row" style="margin-top:10px"><button class="btn" data-run="' + item.id + '" data-path="' + item.path + '" data-method="' + item.method + '">' + esc(t('Run')) + '</button></div>' +
      '<pre class="output hidden" id="' + item.id + '-out"></pre>' +
    '</div>'
  ).join('');
}

function viewDocs() {
  const html =
    '<div class="panel">' +
      '<div class="panel-head"><span class="ph-title">How Today Gmail works</span></div>' +
      '<p class="muted" style="margin-top:0">The client never talks to Gmail directly. Each request sends a fixed JSON-only prompt to the connected Today account, which reads Gmail through its own connector, then the panel validates the JSON before returning it.</p>' +
      '<div class="ep"><span class="m get">GET</span><div><span class="mono">/</span><div class="muted">This admin panel</div></div></div>' +
      '<div class="ep"><span class="m post">POST</span><div><span class="mono">/api/login/otp</span><div class="muted">Send a Today email login code</div></div></div>' +
      '<div class="ep"><span class="m post">POST</span><div><span class="mono">/api/login/verify</span><div class="muted">Verify the code and save the single account session</div></div></div>' +
      '<div class="ep"><span class="m post">POST</span><div><span class="mono">/api/mail/list</span><div class="muted">List Gmail metadata with a JSON prompt</div></div></div>' +
      '<div class="ep"><span class="m post">POST</span><div><span class="mono">/api/mail/get</span><div class="muted">Fetch the full body of exactly one email</div></div></div>' +
      '<div class="ep"><span class="m get">GET</span><div><span class="mono">/api/logs</span><div class="muted">Recent request log entries</div></div></div>' +
      '<div class="ep"><span class="m get">GET</span><div><span class="mono">/api/settings</span><div class="muted">Read the active config and tunnel state</div></div></div>' +
    '</div>' + runnableDocs();
  $('#view').innerHTML = html;
  $$('button[data-run]').forEach((btn) => {
    btn.onclick = async () => {
      const id = btn.dataset.run;
      const out = $('#' + id + '-out');
      out.classList.remove('hidden');
      out.textContent = 'Running...';
      try {
        let body;
        if (btn.dataset.method === 'POST') {
          const raw = $('#' + id + '-body').value.trim();
          body = raw ? JSON.parse(raw) : {};
        }
        const data = await api(btn.dataset.path, btn.dataset.method, body);
        out.textContent = JSON.stringify(data, null, 2);
      } catch (err) {
        out.textContent = JSON.stringify(err.payload || { ok: false, error: err.message }, null, 2);
      }
    };
  });
}

async function loadLogs() {
  try {
    const data = await api('/api/logs?limit=200');
    state.logs = data.logs || [];
    renderLogsTable();
  } catch (err) { toast(err.message, 'err'); }
}

function renderLogsTable() {
  const box = $('#logs-box');
  if (!box) return;
  if (!state.logs.length) {
    box.innerHTML = '<div class="muted">' + esc(t('No logs yet')) + '</div>';
    return;
  }
  box.innerHTML = '<table class="table"><thead><tr><th>Time</th><th>Method</th><th>Path</th><th>Status</th><th>ms</th><th>Note</th></tr></thead><tbody>' +
    state.logs.map((item) =>
      '<tr><td>' + esc(item.time) + '</td><td>' + esc(item.method) + '</td><td class="mono">' + esc(item.path) + '</td>' +
      '<td>' + esc(item.status) + '</td><td>' + esc(item.ms) + '</td><td>' + esc(item.note) + '</td></tr>'
    ).join('') + '</tbody></table>';
}

function viewLogs() {
  $('#view').innerHTML =
    '<div class="panel">' +
      '<div class="panel-head"><span class="ph-title">' + esc(t('Logs')) + '</span>' +
      '<div class="row"><button id="logs-refresh" class="btn ghost sm">' + esc(t('Refresh')) + '</button>' +
      '<button id="logs-clear" class="btn danger sm">' + esc(t('Clear')) + '</button></div></div>' +
      '<div id="logs-box"><div class="muted">Loading...</div></div>' +
    '</div>';
  $('#logs-refresh').onclick = loadLogs;
  $('#logs-clear').onclick = async () => {
    try { await api('/api/logs', 'DELETE'); await loadLogs(); } catch (err) { toast(err.message, 'err'); }
  };
  loadLogs();
}

function viewSettings() {
  const s = state.session;
  const cfg = state.settings ? state.settings.config : null;
  const cfgText = cfg ? JSON.stringify(cfg, null, 2) : '';
  const html =
    '<div class="panel">' +
      '<div class="panel-head"><span class="ph-title">General</span></div>' +
      '<div class="kv">' +
        '<div class="k">' + esc(t('Theme')) + '</div><div class="row"><select id="set-theme" class="btn ghost"><option value="dark"' + (state.theme === 'dark' ? ' selected' : '') + '>' + esc(t('Dark')) + '</option><option value="light"' + (state.theme === 'light' ? ' selected' : '') + '>' + esc(t('Light')) + '</option></select></div>' +
        '<div class="k">' + esc(t('Language')) + '</div><div class="row"><select id="set-lang" class="btn ghost"><option value="en"' + (state.lang === 'en' ? ' selected' : '') + '>English</option><option value="id"' + (state.lang === 'id' ? ' selected' : '') + '>Bahasa Indonesia</option></select></div>' +
      '</div>' +
    '</div>' +
    '<div class="panel"><div class="panel-head"><span class="ph-title">' + esc(t('Session')) + '</span></div>' +
      '<div class="kv">' +
        '<div class="k">' + esc(t('Connected account')) + '</div><div>' + esc(s.email || '-') + '</div>' +
        '<div class="k">' + esc(t('Tunnel')) + '</div><div class="row">' + (s.tunnel ? '<span class="mono">' + esc(s.tunnel.url) + '</span><button id="copy-tunnel" class="btn ghost sm">' + esc(t('Copy')) + '</button>' : '-') + '</div></div>' +
      '<div class="hr"></div><div class="row">' +
        (s.connected ? '<button id="set-connect" class="btn ghost">Reconnect account</button><button id="set-disconnect" class="btn danger">' + esc(t('Disconnect')) + '</button>' : '<button id="set-connect" class="btn">' + esc(t('Connect Today account')) + '</button>') +
      '</div>' +
    '</div>' +
    '<div class="panel"><div class="panel-head"><span class="ph-title">' + esc(t('Model')) + '</span></div>' +
      '<div class="kv"><div class="k">' + esc(t('Active model')) + '</div><div class="row"><select id="set-model" class="btn ghost">' + modelOptions() + '</select></div></div>' +
    '</div>' +
    '<div class="panel"><div class="panel-head"><span class="ph-title">Runtime config</span></div>' +
      '<pre class="output" style="margin-top:0">' + esc(cfgText) + '</pre>' +
      '<p class="muted" style="margin-bottom:0">Edit config.json on disk then restart the service. Mail cache and limit values live there.</p>' +
    '</div>' +
    '<div class="panel"><div class="panel-head"><span class="ph-title">About</span></div>' +
      '<div class="kv"><div class="k">' + esc(t('Version')) + '</div><div>' + esc(state.settings ? state.settings.version : '-') + '</div>' +
      '<div class="k">Today build</div><div>' + esc(cfg ? cfg.today.app_build : '-') + '</div>' +
      '<div class="k">Today version</div><div>' + esc(cfg ? cfg.today.app_version : '-') + '</div></div>' +
    '</div>';
  $('#view').innerHTML = html;
  const setModel = $('#set-model');
  if (setModel) setModel.onchange = async (ev) => { await pickModel(ev.target.value); };
  $('#set-theme').onchange = (ev) => { state.theme = ev.target.value; localStorage.setItem('tg.theme', state.theme); applyTheme(); };
  $('#set-lang').onchange = (ev) => { state.lang = ev.target.value; applyLang(); };
  const connect = $('#set-connect');
  if (connect) connect.onclick = openConnectModal;
  const disconnect = $('#set-disconnect');
  if (disconnect) disconnect.onclick = async () => {
    if (!confirm('Disconnect the saved Today session?')) return;
    await api('/api/logout', 'POST', {});
    await refreshSession();
    renderView();
  };
  const copy = $('#copy-tunnel');
  if (copy) copy.onclick = () => { navigator.clipboard.writeText(s.tunnel.url); toast('Tunnel link copied', 'ok'); };
}

function renderView() {
  if (state.view === 'account') viewAccount();
  else if (state.view === 'docs') viewDocs();
  else if (state.view === 'logs') viewLogs();
  else if (state.view === 'settings') viewSettings();
  else viewMail();
}

async function switchView(view) {
  state.view = view;
  renderNav();
  if (view === 'settings') {
    try { state.settings = await api('/api/settings'); } catch (err) { toast(err.message, 'err'); }
  }
  renderView();
}

async function boot() {
  applyTheme();
  document.documentElement.setAttribute('data-theme', state.theme);
  try { await refreshSession(); } catch (err) {}
  await refreshModels();
  $$('#nav .nav-item').forEach((btn) => {
    btn.dataset.labelEn = btn.textContent;
    btn.onclick = () => switchView(btn.dataset.view);
  });
  $('#theme-btn').onclick = () => {
    state.theme = state.theme === 'dark' ? 'light' : 'dark';
    localStorage.setItem('tg.theme', state.theme);
    applyTheme();
    if (state.view === 'settings') renderView();
  };
  $('#lang-btn').onclick = () => {
    state.lang = state.lang === 'en' ? 'id' : 'en';
    applyLang();
  };
  $('#modal-close').onclick = hideModal;
  $('#modal').onclick = (ev) => { if (ev.target.id === 'modal') hideModal(); };
  applyLang();
}

boot();
