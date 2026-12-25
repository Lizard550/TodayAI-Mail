/* TodayAI-Mail interactive demo.
 *
 * This file is only loaded by the GitHub Pages demo build. It replaces
 * window.fetch for the panel API paths with an in browser simulation
 * that answers with the same JSON shapes as the Rust server, so the
 * real panel assets run unchanged against sample data. There is no
 * backend, no api key, and no real account anywhere in here. State
 * lives in memory and resets on reload.
 */
(() => {
  'use strict';

  const REPO_URL = 'https://github.com/Yuurisan-N1/TodayAI-Mail';
  const VERSION = '1.0.0';

  function iso(hoursAgo) {
    return new Date(Date.now() - hoursAgo * 3600 * 1000).toISOString();
  }

  function conn(email, id, daysAgo) {
    return {
      email: email,
      connectionId: id,
      provider: 'google',
      status: 'connected',
      connectedAt: iso(daysAgo * 24),
    };
  }

  function seedState() {
    return {
      accounts: [
        {
          id: 'today-1',
          email: 'alice.today@example.com',
          gmail: [
            conn('alice.work@example.com', 'demo-conn-1', 21),
            conn('alice.personal@example.com', 'demo-conn-2', 20),
            conn('alice.shopping@example.com', 'demo-conn-3', 14),
            conn('alice.travel@example.com', 'demo-conn-4', 9),
            conn('alice.news@example.com', 'demo-conn-5', 4),
          ],
          max: 5,
          last_checked: iso(2),
          session_expired: false,
          session_expired_at: null,
        },
        {
          id: 'today-2',
          email: 'bob.today@example.com',
          gmail: [
            conn('bob.main@example.com', 'demo-conn-6', 30),
            conn('bob.backup@example.com', 'demo-conn-7', 12),
          ],
          max: 5,
          last_checked: iso(50),
          session_expired: true,
          session_expired_at: iso(49),
        },
        {
          id: 'today-3',
          email: 'carol.today@example.com',
          gmail: [
            conn('carol.main@example.com', 'demo-conn-8', 7),
            conn('carol.work@example.com', 'demo-conn-9', 6),
            conn('carol.family@example.com', 'demo-conn-10', 2),
          ],
          max: 5,
          last_checked: iso(1),
          session_expired: false,
          session_expired_at: null,
        },
      ],
      model: 'deepseek-v4.1-flash',
      models: [
        'deepseek-v4.1-flash',
        'qwen3.8-27b',
        'glm-5.3-flash',
        'kimi-k3.1-pro',
        'minimax-m3.1-flash',
      ],
      logs: [],
      audit: [],
      pendingConnects: {},
      connectSeq: 100,
      accountSeq: 3,
    };
  }

  let state = seedState();

  function stamp() {
    const d = new Date();
    const pad = (n) => String(n).padStart(2, '0');
    return pad(d.getDate()) + '-' + pad(d.getMonth() + 1) + '-' + d.getFullYear() +
      ' ' + pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':' + pad(d.getSeconds());
  }

  function record(method, path, status, ms, note) {
    state.logs.push({ time: stamp(), method: method, path: path, status: status, ms: ms, note: note });
    if (state.logs.length > 200) state.logs.shift();
  }

  function audit(method, path, status) {
    state.audit.push({
      time: new Date().toISOString(),
      ip: '127.0.0.1',
      forwarded_for: '',
      method: method,
      path: path,
      key: 'full',
      status: status,
    });
    if (state.audit.length > 200) state.audit.shift();
  }

  [
    ['GET', '/api/session', 200, 3, 'session status read'],
    ['GET', '/api/accounts', 200, 2, 'account map read'],
    ['POST', '/api/mail/inbox', 200, 2410, 'inbox read for alice.work@example.com'],
    ['POST', '/api/mail/direct/accounts', 200, 4, 'direct accounts answered from the map'],
  ].forEach((row) => { record(row[0], row[1], row[2], row[3], row[4]); audit(row[0], row[1], row[2]); });

  function accountJson(acct) {
    return {
      id: acct.id,
      email: acct.email,
      gmail_accounts: acct.gmail.map((item) => item.email),
      connections: acct.gmail,
      limits: {
        max_google_accounts: acct.max,
        current_google_accounts: acct.gmail.length,
      },
      last_checked: acct.last_checked,
      session_expired: acct.session_expired,
      session_expired_at: acct.session_expired_at,
    };
  }

  function allGmail() {
    const out = [];
    state.accounts.forEach((acct) => acct.gmail.forEach((item) => out.push(item.email)));
    return out;
  }

  function ownerOf(gmail) {
    const wanted = String(gmail || '').trim().toLowerCase();
    return state.accounts.find((acct) =>
      acct.gmail.some((item) => item.email.toLowerCase() === wanted)) || null;
  }

  /* Sample mail. Every connected Gmail gets the same senders with its
   * own address filled in, so any From and To pair a visitor tries
   * from the hint in the demo banner returns messages with otp and
   * urls filled the way the real extraction returns them. */
  function messagesFor(to) {
    const base = [
      {
        from: 'security@example.com',
        subject: 'Your sign in code',
        hours: 1,
        snippet: 'Use code 483920 to finish signing in. The code expires in 10 minutes.',
        otp: '483920',
        urls: ['https://example.com/verify?token=demo-token-483920'],
        unread: true,
        body: 'Hi,\n\nUse code 483920 to finish signing in.\n\nOr open this link:\nhttps://example.com/verify?token=demo-token-483920\n\nThe code expires in 10 minutes. If you did not ask for it, ignore this email.\n',
        attachments: [],
      },
      {
        from: 'security@example.com',
        subject: 'New device signed in',
        hours: 26,
        snippet: 'A new device signed in to your account. Review it if this was not you.',
        otp: null,
        urls: ['https://example.com/account/activity'],
        unread: false,
        body: 'Hi,\n\nA new device signed in to your account.\n\nReview recent activity:\nhttps://example.com/account/activity\n\nIf this was you, no action is needed.\n',
        attachments: [],
      },
      {
        from: 'billing@example.com',
        subject: 'Invoice for May, payment due',
        hours: 5,
        snippet: 'Your invoice is ready. Total due 19.00 USD, due in 7 days.',
        otp: null,
        urls: ['https://example.com/billing/invoice/1042'],
        unread: true,
        body: 'Hello,\n\nYour invoice for May is ready.\n\nTotal due: 19.00 USD\nDue date: in 7 days\n\nView and pay:\nhttps://example.com/billing/invoice/1042\n\nThe PDF copy is attached.\n',
        attachments: ['invoice-1042.pdf'],
      },
      {
        from: 'billing@example.com',
        subject: 'Payment received, thank you',
        hours: 74,
        snippet: 'We received your payment of 19.00 USD. Your receipt is attached.',
        otp: null,
        urls: [],
        unread: false,
        body: 'Hello,\n\nWe received your payment of 19.00 USD.\n\nYour receipt is attached to this email.\n',
        attachments: ['receipt.pdf'],
      },
      {
        from: 'newsletter@example.com',
        subject: 'This week in open source',
        hours: 9,
        snippet: 'Five projects worth a look, plus the release notes roundup.',
        otp: null,
        urls: ['https://example.com/newsletter/this-week', 'https://example.com/unsubscribe'],
        unread: true,
        body: 'This week in open source\n\nFive projects worth a look, plus the release notes roundup.\n\nRead it here:\nhttps://example.com/newsletter/this-week\n\nUnsubscribe:\nhttps://example.com/unsubscribe\n',
        attachments: [],
      },
      {
        from: 'alerts@example.com',
        subject: 'Password reset requested',
        hours: 3,
        snippet: 'Reset your password with code A7K9Q2 or the link in this email.',
        otp: 'A7K9Q2',
        urls: ['https://example.com/reset?token=demo-reset-a7k9q2'],
        unread: true,
        body: 'Hi,\n\nA password reset was requested for your account.\n\nReset code: A7K9Q2\nOr open:\nhttps://example.com/reset?token=demo-reset-a7k9q2\n\nIf you did not request this, ignore this email.\n',
        attachments: [],
      },
    ];
    return base.map((item, index) => ({
      id: 'demo-msg-' + to.replace(/[^a-z0-9]+/gi, '-') + '-' + index,
      from: item.from,
      to: to,
      cc: '',
      subject: item.subject,
      date: iso(item.hours),
      snippet: item.snippet,
      unread: item.unread,
      otp: item.otp,
      urls: item.urls,
      body_text: item.body,
      attachments: item.attachments,
      truncated: false,
    }));
  }

  function metaOf(message) {
    return {
      id: message.id,
      from: message.from,
      to: message.to,
      subject: message.subject,
      date: message.date,
      snippet: message.snippet,
      unread: message.unread,
      otp: message.otp,
      urls: message.urls,
    };
  }

  function findMessage(id) {
    for (const gmail of allGmail()) {
      const hit = messagesFor(gmail).find((item) => item.id === id);
      if (hit) return hit;
    }
    return null;
  }

  function expiredError(acct) {
    return {
      status: 401,
      body: {
        ok: false,
        error: 'session_expired',
        detail: 'the Today session for ' + acct.email +
          ' has expired, log in again to keep reading its Gmail',
      },
    };
  }

  function fail(status, error, detail) {
    return { status: status, body: { ok: false, error: error, detail: detail } };
  }

  function ok(body) {
    return { status: 200, body: Object.assign({ ok: true }, body) };
  }

  /* Demo backup sealing. This mirrors the real envelope shape but is
   * only an obfuscated sample payload, never real encryption of real
   * data, and the file says so in its demo field. */
  function sealBackup(password) {
    const payload = JSON.stringify({
      v: 1,
      created_at: new Date().toISOString(),
      accounts: state.accounts,
      model: state.model,
    });
    let hash = 0;
    for (let i = 0; i < password.length; i += 1) {
      hash = ((hash << 5) - hash + password.charCodeAt(i)) | 0;
    }
    const bytes = new TextEncoder().encode(payload);
    const sealed = bytes.map((byte, index) =>
      byte ^ password.charCodeAt(index % password.length));
    let binary = '';
    sealed.forEach((byte) => { binary += String.fromCharCode(byte); });
    return {
      format: 'todayai-mail-backup',
      v: 1,
      demo: true,
      created_at: new Date().toISOString(),
      kdf: 'demo-only',
      iterations: 0,
      salt: 'demo',
      nonce: 'demo',
      alg: 'demo-xor',
      check: hash,
      ciphertext: btoa(binary),
    };
  }

  function openBackup(password, envelope) {
    if (!envelope || envelope.format !== 'todayai-mail-backup') {
      return { error: 'this file is not a supported TodayAI Mail backup' };
    }
    let hash = 0;
    for (let i = 0; i < password.length; i += 1) {
      hash = ((hash << 5) - hash + password.charCodeAt(i)) | 0;
    }
    if (envelope.check !== hash) {
      return { error: 'the backup password is wrong or the file is damaged' };
    }
    try {
      const binary = atob(envelope.ciphertext);
      const bytes = new Uint8Array(binary.length);
      for (let i = 0; i < binary.length; i += 1) {
        bytes[i] = binary.charCodeAt(i) ^ password.charCodeAt(i % password.length);
      }
      return { payload: JSON.parse(new TextDecoder().decode(bytes)) };
    } catch (err) {
      return { error: 'the backup password is wrong or the file is damaged' };
    }
  }

  function route(method, path, body) {
    const query = path.includes('?') ? path.slice(path.indexOf('?') + 1) : '';
    const clean = path.split('?')[0];
    const limitParam = Number(new URLSearchParams(query).get('limit') || 200);

    if (clean === '/healthz') {
      return ok({
        connected: state.accounts.length > 0,
        accounts: state.accounts.length,
        auth_required: true,
        version: VERSION,
      });
    }

    if (clean === '/api/session') {
      const first = state.accounts[0];
      return ok({
        connected: !!first,
        email: first ? first.email : '',
        accounts: state.accounts.length,
        tunnel: null,
      });
    }

    if (clean === '/api/accounts' && method === 'GET') {
      return ok({
        accounts: state.accounts.map(accountJson),
        gmail_accounts: allGmail(),
      });
    }

    if (clean === '/api/accounts/refresh') {
      const acct = state.accounts.find((item) => item.id === body.account_id);
      if (!acct) return fail(404, 'not_found', 'no Today account matched the given account_id');
      if (acct.session_expired) return expiredError(acct);
      acct.last_checked = new Date().toISOString();
      return ok({ account: accountJson(acct) });
    }

    if (clean === '/api/accounts/remove') {
      const before = state.accounts.length;
      state.accounts = state.accounts.filter((item) => item.id !== body.account_id);
      if (state.accounts.length === before) {
        return fail(404, 'not_found', 'no Today account matched the given account_id');
      }
      return ok({ accounts: state.accounts.length });
    }

    if (clean === '/api/login/otp') {
      if (!body.email || !String(body.email).includes('@')) {
        return fail(400, 'json_error', 'the login request needs an email field');
      }
      return ok({});
    }

    if (clean === '/api/login/verify') {
      const email = String(body.email || '').trim().toLowerCase();
      const code = String(body.code || '').trim();
      if (!email || code.length < 4) {
        return fail(400, 'auth_error', 'the login code was not accepted');
      }
      let acct = state.accounts.find((item) => item.email.toLowerCase() === email);
      if (acct) {
        acct.session_expired = false;
        acct.session_expired_at = null;
        acct.last_checked = new Date().toISOString();
      } else {
        state.accountSeq += 1;
        const prefix = email.split('@')[0].replace(/[^a-z0-9.]+/gi, '.');
        acct = {
          id: 'today-' + state.accountSeq,
          email: email,
          gmail: [
            conn(prefix + '.main@example.com', 'demo-conn-' + (++state.connectSeq), 0),
            conn(prefix + '.work@example.com', 'demo-conn-' + (++state.connectSeq), 0),
          ],
          max: 5,
          last_checked: new Date().toISOString(),
          session_expired: false,
          session_expired_at: null,
        };
        state.accounts.push(acct);
      }
      return ok({ email: acct.email, account_id: acct.id, accounts: state.accounts.length });
    }

    if (clean === '/api/logout') {
      state.accounts = [];
      return ok({});
    }

    if (clean === '/api/mail/direct/accounts') {
      if (!state.accounts.length) return fail(401, 'auth_error', 'no Today account is connected');
      const selected = body.account_id
        ? state.accounts.filter((item) => item.id === body.account_id)
        : state.accounts;
      if (!selected.length) {
        return fail(404, 'not_found', 'no Today account matched the given account_id');
      }
      if (body.refresh) {
        const acct = selected[0];
        if (acct.session_expired) return expiredError(acct);
        acct.last_checked = new Date().toISOString();
      }
      const connections = [];
      let maxTotal = 0;
      let currentTotal = 0;
      selected.forEach((acct) => {
        maxTotal += acct.max;
        currentTotal += acct.gmail.length;
        acct.gmail.forEach((item) => connections.push(Object.assign({}, item, {
          today_account_id: acct.id,
          today_email: acct.email,
        })));
      });
      return ok({
        gmail_accounts: connections.map((item) => item.email),
        limits: { max_google_accounts: maxTotal, current_google_accounts: currentTotal },
        connections: connections,
        accounts: selected.map(accountJson),
        cached: !body.refresh,
      });
    }

    if (clean === '/api/mail/direct/connect') {
      const acct = body.account_id
        ? state.accounts.find((item) => item.id === body.account_id)
        : state.accounts[0];
      if (!acct) return fail(404, 'not_found', 'no Today account matched the given account_id');
      if (acct.session_expired) return expiredError(acct);
      if (acct.gmail.length >= acct.max) {
        return fail(400, 'config_error', 'this Today account has no free Gmail slots');
      }
      const stateId = 'demo-state-' + (++state.connectSeq);
      state.pendingConnects[stateId] = { accountId: acct.id, polls: 0 };
      return ok({
        authorization_url: 'https://example.com/demo-google-sign-in?state=' + stateId,
        state: stateId,
        expires_in_seconds: 1800,
      });
    }

    if (clean === '/api/mail/direct/connect/status') {
      const pending = state.pendingConnects[body.state];
      if (!pending) return fail(404, 'not_found', 'no pending Gmail connect matched the given state');
      pending.polls += 1;
      if (pending.polls < 2) {
        return ok({ status: 'pending', done: false, email: '', error_code: '', error_message: '' });
      }
      delete state.pendingConnects[body.state];
      const acct = state.accounts.find((item) => item.id === pending.accountId);
      if (!acct) return fail(404, 'not_found', 'the Today account was removed during connect');
      let n = acct.gmail.length + 1;
      let email = 'demo.user' + n + '@example.com';
      while (ownerOf(email)) { n += 1; email = 'demo.user' + n + '@example.com'; }
      acct.gmail.push(conn(email, 'demo-conn-' + (++state.connectSeq), 0));
      acct.last_checked = new Date().toISOString();
      return ok({ status: 'connected', done: true, email: email, error_code: '', error_message: '' });
    }

    if (clean === '/api/mail/direct/disconnect') {
      for (const acct of state.accounts) {
        const index = acct.gmail.findIndex((item) =>
          item.connectionId === body.connectionId || item.email === body.email);
        if (index >= 0) {
          acct.gmail.splice(index, 1);
          acct.last_checked = new Date().toISOString();
          return ok({ disconnected: true });
        }
      }
      return fail(404, 'not_found', 'no Gmail connection matched the given connectionId');
    }

    if (clean === '/api/mail/list' || clean === '/api/mail/inbox') {
      if (clean === '/api/mail/list' && !body.from && !body.to) {
        return route('POST', '/api/mail/direct/accounts', {});
      }
      const to = String(body.to || '').trim();
      const owner = ownerOf(to);
      if (to && !owner) {
        return fail(404, 'not_found',
          'the gmail ' + to + ' is not connected to any Today account in the map');
      }
      if (owner && owner.session_expired) return expiredError(owner);
      let items = messagesFor(to || allGmail()[0] || 'alice.work@example.com');
      if (body.from) {
        const wanted = String(body.from).toLowerCase();
        items = items.filter((item) => item.from.toLowerCase().includes(wanted));
      }
      if (body.subject) {
        const wanted = String(body.subject).toLowerCase();
        items = items.filter((item) => item.subject.toLowerCase().includes(wanted));
      }
      if (body.unread === true) items = items.filter((item) => item.unread);
      if (body.unread === false) items = items.filter((item) => !item.unread);
      if (body.since) {
        const since = new Date(body.since).getTime();
        if (!isNaN(since)) items = items.filter((item) => new Date(item.date).getTime() >= since);
      }
      const limit = Math.max(1, Math.min(25, Number(body.limit || 10)));
      return ok({ messages: items.slice(0, limit).map(metaOf) });
    }

    if (clean === '/api/mail/get') {
      const message = findMessage(body.id) ||
        messagesFor(body.to || allGmail()[0] || 'alice.work@example.com')
          .find((item) => item.subject === body.subject) || null;
      if (!message) return fail(404, 'not_found', 'no indexed email matched the given id');
      const owner = ownerOf(message.to);
      if (owner && owner.session_expired) return expiredError(owner);
      return ok({ message: message });
    }

    if (clean === '/api/models') {
      return ok({ models: state.accounts.length ? state.models : [], selected: state.model });
    }

    if (clean === '/api/model') {
      const model = String(body.model || '').trim();
      if (!state.models.includes(model)) {
        return fail(400, 'config_error', 'the model ' + model + ' is not available');
      }
      state.model = model;
      return ok({ selected: state.model });
    }

    if (clean === '/api/settings') {
      const first = state.accounts[0];
      return ok({
        version: VERSION,
        connected: !!first,
        email: first ? first.email : '',
        accounts: state.accounts.length,
        api_key_set: true,
        readonly_api_key_set: true,
        tunnel: null,
        config: {
          settings: { sleep_seconds: 3600 },
          server: {
            host: '127.0.0.1',
            port: 8787,
            api_key: '',
            readonly_api_key: '',
            mail_rate_limit_per_minute: 60,
          },
          mail: { list_cache_seconds: 30, detail_cache_seconds: 300 },
          today: {
            web_origin: 'https://today.ai',
            api_origin: 'https://today.ai/api/cloud',
            token_audience: 'https://api.today.ai',
            app_version: 'demo',
            app_build: 0,
            poll_interval_ms: 1000,
            poll_timeout_seconds: 120,
          },
        },
      });
    }

    if (clean === '/api/logs' && method === 'GET') {
      return ok({ logs: state.logs.slice(-limitParam).reverse() });
    }

    if (clean === '/api/logs' && method === 'DELETE') {
      state.logs = [];
      return ok({});
    }

    if (clean === '/api/audit') {
      return ok({ audit: state.audit.slice(-limitParam).reverse() });
    }

    if (clean === '/api/backup') {
      const password = String(body.password || '');
      if (password.length < 8) {
        return fail(400, 'config_error', 'the backup password needs at least 8 characters');
      }
      if (!state.accounts.length) {
        return fail(400, 'config_error', 'there is no Today account to back up yet');
      }
      return ok({
        filename: 'todayai-mail-backup-demo.json',
        backup: sealBackup(password),
      });
    }

    if (clean === '/api/restore') {
      const password = String(body.password || '');
      const envelope = typeof body.backup === 'string'
        ? (() => { try { return JSON.parse(body.backup); } catch (err) { return null; } })()
        : body.backup;
      const opened = openBackup(password, envelope);
      if (opened.error) return fail(400, 'config_error', opened.error);
      state.accounts = opened.payload.accounts || [];
      state.model = opened.payload.model || state.model;
      return ok({ accounts: state.accounts.length });
    }

    return fail(404, 'not_found', 'no demo route for ' + method + ' ' + clean);
  }

  function delayFor(path) {
    if (path.includes('/api/mail/inbox') || path.includes('/api/mail/get')) return 1400;
    if (path.includes('/api/login/')) return 700;
    if (path.includes('/connect')) return 500;
    return 220;
  }

  const realFetch = window.fetch.bind(window);

  window.fetch = async (input, init) => {
    const url = typeof input === 'string' ? input : (input && input.url) || '';
    const path = url.startsWith('http') ? new URL(url).pathname + new URL(url).search : url;
    if (!path.startsWith('/api/') && path !== '/healthz') {
      return realFetch(input, init);
    }
    const method = ((init && init.method) || 'GET').toUpperCase();
    let body = {};
    if (init && init.body) {
      try { body = JSON.parse(init.body); } catch (err) { body = {}; }
    }
    const started = performance.now();
    await new Promise((resolve) => setTimeout(resolve, delayFor(path)));
    const result = route(method, path, body || {});
    const ms = Math.round(performance.now() - started);
    if (!path.startsWith('/api/logs')) {
      record(method, path.split('?')[0], result.status, ms, 'demo simulation');
      audit(method, path.split('?')[0], result.status);
    }
    return new Response(JSON.stringify(result.body), {
      status: result.status,
      headers: { 'Content-Type': 'application/json' },
    });
  };

  /* Demo banner. Uses the panel tokens so it follows dark and light
   * mode, and the panel dictionaries so it follows the language. */
  function bannerText() {
    const t = window.I18N ? window.I18N.t : (text) => text;
    return {
      title: t('Interactive demo with sample data'),
      sub: t('Nothing here is real. Try From security@example.com, To any Gmail in the list, any login code works.'),
      install: t('Install it yourself'),
      reset: t('Reset demo'),
    };
  }

  function paintBanner() {
    let bar = document.getElementById('demo-bar');
    if (!bar) {
      bar = document.createElement('div');
      bar.id = 'demo-bar';
      document.body.appendChild(bar);
    }
    const text = bannerText();
    const signature = text.title + '|' + text.sub + '|' + text.install + '|' + text.reset;
    if (bar.dataset.signature === signature) return;
    bar.dataset.signature = signature;
    bar.innerHTML =
      '<span class="demo-dot" aria-hidden="true"></span>' +
      '<span class="demo-text"><strong></strong><span></span></span>' +
      '<a class="demo-link" target="_blank" rel="noopener noreferrer"></a>' +
      '<button class="demo-reset" type="button"></button>';
    bar.querySelector('strong').textContent = text.title;
    bar.querySelector('.demo-text span').textContent = text.sub;
    const link = bar.querySelector('.demo-link');
    link.href = REPO_URL;
    link.textContent = text.install;
    const reset = bar.querySelector('.demo-reset');
    reset.textContent = text.reset;
    reset.addEventListener('click', () => window.location.reload());
  }

  function startBanner() {
    paintBanner();
    /* Language changes remount the shell, so repaint the banner text
     * when the dictionary answer changes. */
    setInterval(paintBanner, 800);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', startBanner);
  } else {
    startBanner();
  }

  window.__todayDemo = { route: route, reset: () => { state = seedState(); } };
})();
