const GmailAPI = (() => {
  const KEY_STORE = 'todaygmail_api_key';

  function storedKey() {
    try { return localStorage.getItem(KEY_STORE) || ''; } catch (_) { return ''; }
  }

  function saveKey(key) {
    try {
      if (key) localStorage.setItem(KEY_STORE, key);
      else localStorage.removeItem(KEY_STORE);
    } catch (_) {}
  }

  let cancelAt = 0;

  function authError() {
    const label = window.I18N ? I18N.t('API key is required') : 'API key is required';
    const err = new Error(label);
    err.status = 401;
    err.code = 'auth';
    return err;
  }

  async function call(method, path, body, retried) {
    const headers = {};
    if (body !== undefined) headers['Content-Type'] = 'application/json';
    const apiKey = storedKey();
    if (apiKey) headers['X-API-Key'] = apiKey;

    let res;
    try {
      res = await fetch(path, {
        method,
        headers,
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch (_) {
      const err = new Error('Cannot reach the server');
      err.code = 'network';
      throw err;
    }

    const text = await res.text();
    let data = null;
    if (text) {
      try { data = JSON.parse(text); } catch (_) { data = null; }
    }

    // A dead Today session also answers 401, but asking for the api
    // key would be wrong there. Only a missing or wrong key prompts.
    if (res.status === 401 && data && data.error === 'session_expired') {
      const err = new Error(data.detail || 'session_expired');
      err.status = 401;
      err.code = 'session_expired';
      err.payload = data;
      throw err;
    }
    if (res.status === 401 && !retried) {
      if (Date.now() - cancelAt < 1200) throw authError();
      let entered = '';
      if (window.UI && typeof window.UI.askApiKey === 'function') {
        entered = await window.UI.askApiKey();
      } else {
        entered = window.prompt('Enter the api_key from config.json') || '';
      }
      if (entered) {
        saveKey(String(entered).trim());
        cancelAt = 0;
        return call(method, path, body, true);
      }
      cancelAt = Date.now();
      throw authError();
    }
    if (res.status === 401 && retried) saveKey('');

    if (!res.ok || (data && data.ok === false)) {
      const message =
        (data && (data.detail || data.error)) || 'HTTP ' + res.status;
      const err = new Error(message);
      err.status = res.status;
      err.payload = data;
      throw err;
    }

    cancelAt = 0;
    return data;
  }

  function session() {
    return call('GET', '/api/session');
  }

  function sendOtp(email) {
    return call('POST', '/api/login/otp', { email });
  }

  function verifyOtp(email, code) {
    return call('POST', '/api/login/verify', { email, code });
  }

  function logout() {
    return call('POST', '/api/logout', {});
  }

  function mailList(body) {
    return call('POST', '/api/mail/list', body);
  }

  function listAccounts() {
    return call('GET', '/api/accounts');
  }

  function refreshAccount(accountId) {
    return call('POST', '/api/accounts/refresh', { account_id: accountId });
  }

  function removeAccount(accountId) {
    return call('POST', '/api/accounts/remove', { account_id: accountId });
  }

  function mailDirectAccounts(accountId, refresh) {
    const payload = {};
    if (accountId) payload.account_id = accountId;
    if (refresh) payload.refresh = true;
    return call('POST', '/api/mail/direct/accounts', payload);
  }

  function mailDirectConnect(accountId) {
    const payload = {};
    if (accountId) payload.account_id = accountId;
    return call('POST', '/api/mail/direct/connect', payload);
  }

  function mailDirectConnectStatus(state) {
    return call('POST', '/api/mail/direct/connect/status', { state });
  }

  function mailDirectDisconnect(connectionId, email, accountId) {
    const payload = {};
    if (connectionId) payload.connectionId = connectionId;
    if (email) payload.email = email;
    if (accountId) payload.account_id = accountId;
    return call('POST', '/api/mail/direct/disconnect', payload);
  }

  function mailGet(id) {
    return call('POST', '/api/mail/get', { id });
  }

  function listLogs(limit) {
    return call('GET', '/api/logs?limit=' + String(limit || 200));
  }

  function clearLogs() {
    return call('DELETE', '/api/logs');
  }

  function settings() {
    return call('GET', '/api/settings');
  }

  function listModels() {
    return call('GET', '/api/models');
  }

  function setModel(model) {
    return call('POST', '/api/model', { model });
  }

  function createBackup(password) {
    return call('POST', '/api/backup', { password });
  }

  function restoreBackup(password, backup) {
    return call('POST', '/api/restore', { password, backup });
  }

  function runSample(sample, body) {
    if (sample.method === 'POST') return call('POST', sample.path, body || {});
    return call('GET', sample.path);
  }

  return {
    call, session, sendOtp, verifyOtp, logout,
    mailList, listAccounts, refreshAccount, removeAccount,
    mailDirectAccounts, mailDirectConnect, mailDirectConnectStatus,
    mailDirectDisconnect, mailGet, listLogs, clearLogs,
    settings, listModels, setModel, runSample, createBackup, restoreBackup,
  };
})();

window.GmailAPI = GmailAPI;
