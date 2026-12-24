const GmailAPI = (() => {
  async function call(method, path, body) {
    const headers = {};
    if (body !== undefined) headers['Content-Type'] = 'application/json';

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

    if (!res.ok || (data && data.ok === false)) {
      const message =
        (data && (data.detail || data.error)) || 'HTTP ' + res.status;
      const err = new Error(message);
      err.status = res.status;
      err.payload = data;
      throw err;
    }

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

  function runSample(sample, body) {
    if (sample.method === 'POST') return call('POST', sample.path, body || {});
    return call('GET', sample.path);
  }

  return {
    call, session, sendOtp, verifyOtp, logout,
    mailList, mailGet, listLogs, clearLogs,
    settings, listModels, setModel, runSample,
  };
})();

window.GmailAPI = GmailAPI;
