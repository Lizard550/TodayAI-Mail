(() => {
  const root = document.getElementById('root');
  let lastView = '';
  let logSig = '';
  let logTimer = null;
  let shellKeyHandler = null;
  let shellResizeHandler = null;
  let directQuery = '';
  const collapsedAccounts = (() => {
    try {
      const raw = JSON.parse(localStorage.getItem('tg.collapsed') || '[]');
      return new Set(Array.isArray(raw) ? raw : []);
    } catch (err) {
      return new Set();
    }
  })();

  function isCollapsed(id) {
    return collapsedAccounts.has(String(id));
  }

  function setCollapsed(id, on) {
    const key = String(id);
    if (on) collapsedAccounts.add(key);
    else collapsedAccounts.delete(key);
    try {
      localStorage.setItem('tg.collapsed', JSON.stringify(Array.from(collapsedAccounts)));
    } catch (err) {}
  }

  function mountShell() {
    lastView = '';
    const brand =
      '<div class="brand">' +
        '<div class="brand-mark">' + UI.icon('mail') + '</div>' +
        '<div class="brand-text"><strong>Today Gmail</strong><span>' + UI.esc(I18N.t('Mail panel')) + '</span></div>' +
      '</div>';

    root.innerHTML =
      '<div class="shell">' +
        '<header class="mbar">' + brand +
          '<button class="mbar-btn" id="nav-toggle" aria-label="Open menu"' +
            ' aria-expanded="false" aria-controls="rail">' +
            '<span class="mbar-glyph" aria-hidden="true"><i></i><i></i><i></i></span>' +
          '</button>' +
        '</header>' +
        '<aside class="rail" id="rail" tabindex="-1">' +
          brand +
          '<nav class="nav" aria-label="Sections">' +
            '<span class="nav-pill" aria-hidden="true"></span>' +
            '<a class="nav-item" href="#mail" data-view="mail">' + UI.icon('mail') + '<span>' + UI.esc(I18N.t('Mail')) + '</span></a>' +
            '<a class="nav-item" href="#direct" data-view="direct">' + UI.icon('bolt2') + '<span>' + UI.esc(I18N.t('Direct')) + '</span></a>' +
            '<a class="nav-item" href="#account" data-view="account">' + UI.icon('user') + '<span>' + UI.esc(I18N.t('Account')) + '</span></a>' +
            '<a class="nav-item" href="#docs" data-view="docs">' + UI.icon('code') + '<span>' + UI.esc(I18N.t('Docs')) + '</span></a>' +
            '<a class="nav-item" href="#logs" data-view="logs">' + UI.icon('clock') + '<span>' + UI.esc(I18N.t('Logs')) + '</span></a>' +
            '<a class="nav-item" href="#settings" data-view="settings">' + UI.icon('sliders') + '<span>' + UI.esc(I18N.t('Settings')) + '</span></a>' +
          '</nav>' +
        '</aside>' +
        '<div class="drawer-scrim" id="scrim"></div>' +
        '<main class="main" id="main"></main>' +
      '</div>';

    const rail = document.getElementById('rail');
    const toggle = document.getElementById('nav-toggle');
    const scrim = document.getElementById('scrim');
    let drawerOpen = false;

    function setDrawer(open, restoreFocus) {
      drawerOpen = open;
      rail.classList.toggle('is-open', open);
      scrim.classList.toggle('is-on', open);
      toggle.setAttribute('aria-expanded', String(open));
      toggle.setAttribute('aria-label', open ? 'Close menu' : 'Open menu');
      document.body.classList.toggle('is-drawer', open);
      if (open) {
        movePill();
        setTimeout(() => {
          if (drawerOpen) rail.focus({ preventScroll: true });
        }, 180);
      } else if (restoreFocus) {
        toggle.focus({ preventScroll: true });
      }
    }

    toggle.addEventListener('click', () => setDrawer(!drawerOpen, false));
    scrim.addEventListener('click', () => setDrawer(false, true));

    if (shellKeyHandler) document.removeEventListener('keydown', shellKeyHandler, true);
    shellKeyHandler = (e) => {
      if (e.key === 'Escape' && drawerOpen) {
        e.stopPropagation();
        setDrawer(false, true);
      }
    };
    document.addEventListener('keydown', shellKeyHandler, true);

    if (shellResizeHandler) window.removeEventListener('resize', shellResizeHandler);
    shellResizeHandler = () => {
      if (drawerOpen && window.innerWidth > 900) setDrawer(false, false);
    };
    window.addEventListener('resize', shellResizeHandler);

    root.querySelector('.nav').addEventListener('click', (e) => {
      const link = e.target.closest('[data-view]');
      if (!link) return;
      e.preventDefault();
      Store.set({ view: link.dataset.view });
      if (drawerOpen) setDrawer(false, false);
    });

    bindStore();
    renderView();
  }

  function bindStore() {
    if (window.__tgBound) return;
    window.__tgBound = true;
    Store.subscribe((s) => {
      if (!document.getElementById('main')) return;
      if (s.view !== lastView) {
        lastView = s.view;
        renderView();
        return;
      }
      syncRail();
    });
  }

  function movePill() {
    const nav = root.querySelector('.nav');
    const pill = nav && nav.querySelector('.nav-pill');
    if (!nav || !pill) return;
    const active = nav.querySelector('.nav-item[aria-current="page"]');
    if (!active) {
      pill.classList.remove('on');
      return;
    }
    const a = active.getBoundingClientRect();
    const n = nav.getBoundingClientRect();
    pill.style.width = a.width + 'px';
    pill.style.height = a.height + 'px';
    pill.style.transform = 'translate(' + (a.left - n.left) + 'px,' + (a.top - n.top) + 'px)';
    pill.classList.add('on');
  }

  function syncRail() {
    const s = Store.get();
    root.querySelectorAll('.nav-item').forEach((item) => {
      if (item.dataset.view === s.view) item.setAttribute('aria-current', 'page');
      else item.removeAttribute('aria-current');
    });
    movePill();
  }

  function renderView() {
    const main = document.getElementById('main');
    if (!main) return;
    const s = Store.get();
    main.dataset.view = s.view;
    syncRail();
    const html = document.documentElement;
    html.style.scrollBehavior = 'auto';
    window.scrollTo(0, 0);
    html.style.scrollBehavior = '';
    if (s.view === 'docs') renderDocs(main);
    else if (s.view === 'logs') renderLogs(main);
    else if (s.view === 'settings') renderSettings(main);
    else if (s.view === 'account') renderAccount(main);
    else if (s.view === 'direct') renderDirect(main);
    else renderMail(main);
    syncRail();
  }

  function modelOptions() {
    const s = Store.get();
    const list = s.models.length ? s.models : [s.selectedModel].filter(Boolean);
    return list.map((id) => [id, id]);
  }

  async function pickModel(value) {
    try {
      const data = await GmailAPI.setModel(value);
      Store.set({ selectedModel: (data && data.selected) || value });
      UI.toast(I18N.t('Model set to ') + Store.get().selectedModel, 'ok');
      const native = document.querySelector('#mail-model,#set-model');
      if (native && UI.syncSel) UI.syncSel(native);
    } catch (err) {
      UI.toast(err.message, 'err');
    }
  }

  function otpModal(onDone, prefillEmail) {
    const m = UI.modal({
      title: I18N.t('Connect Today account'),
      sub: I18N.t('OTP is sent by Today'),
      content:
        UI.field('f-email', I18N.t('Account'), prefillEmail || '', { type: 'email', placeholder: 'name@example.com', autocomplete: 'email' }) +
        '<div style="margin-top:14px" id="otp-slot"></div>',
      footer:
        '<button class="btn btn-ghost" data-close>' + UI.esc(I18N.t('Close')) + '</button>' +
        '<button class="btn" data-send>' + UI.esc(I18N.t('Send code')) + '</button>' +
        '<button class="btn btn-primary" data-verify disabled>' + UI.esc(I18N.t('Verify')) + '</button>',
    });

    const sendBtn = m.el.querySelector('[data-send]');
    const verifyBtn = m.el.querySelector('[data-verify]');
    let current = '';

    sendBtn.addEventListener('click', async () => {
      const email = m.el.querySelector('#f-email').value.trim();
      if (!email || !email.includes('@')) {
        UI.toast(I18N.t('That email looks incomplete'), 'warn');
        return;
      }
      sendBtn.disabled = true;
      sendBtn.textContent = I18N.t('Loading');
      try {
        await GmailAPI.sendOtp(email);
        current = email;
        UI.toast(I18N.t('Code sent to ') + email, 'ok');
        m.el.querySelector('#otp-slot').innerHTML =
          UI.field('f-code', I18N.t('Code from the email'), '', { placeholder: '123456', inputmode: 'numeric' });
        verifyBtn.disabled = false;
        m.el.querySelector('#f-code').focus();
      } catch (err) {
        UI.toast(err.message, 'err');
      }
      sendBtn.disabled = false;
      sendBtn.textContent = I18N.t('Send again');
    });

    verifyBtn.addEventListener('click', async () => {
      const code = m.el.querySelector('#f-code');
      if (!current || !code || !code.value.trim()) {
        UI.toast(I18N.t('Paste the code first'), 'warn');
        return;
      }
      verifyBtn.disabled = true;
      verifyBtn.textContent = I18N.t('Loading');
      try {
        await GmailAPI.verifyOtp(current, code.value.trim());
        m.close();
        await Store.loadSession();
        await Store.loadAccounts();
        await Store.loadModels();
        UI.toast(I18N.t('Today account connected as ') + current, 'ok');
        if (onDone) onDone();
        renderView();
      } catch (err) {
        verifyBtn.disabled = false;
        verifyBtn.textContent = I18N.t('Verify');
        UI.toast(err.message, 'err');
      }
    });

    m.el.addEventListener('keydown', (e) => {
      if (e.key !== 'Enter') return;
      if (document.activeElement === m.el.querySelector('#f-email')) sendBtn.click();
      else if (document.activeElement === m.el.querySelector('#f-code') && !verifyBtn.disabled) verifyBtn.click();
    });
  }

  async function disconnectSession() {
    const sure = await UI.confirm({
      title: I18N.t('Disconnect the saved Today session?'),
      confirmText: I18N.t('Disconnect'),
      danger: true,
    });
    if (!sure) return;
    try {
      await GmailAPI.logout();
      await Store.loadSession();
      await Store.loadAccounts();
      await Store.loadModels();
      UI.toast(I18N.t('Today session removed'), 'ok');
      renderView();
    } catch (err) {
      UI.toast(err.message, 'err');
    }
  }


  function expiredRow(acct) {
    if (!acct.session_expired) return '';
    return '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Session expired')) + '</div>' +
      '<div class="d">' + UI.esc(I18N.t('This Today session has expired. Log in again to keep reading its Gmail.')) + '</div></div>' +
      '<div class="v ctl"><button class="btn btn-primary" type="button" data-relogin-account="' + UI.esc(acct.email || '') + '">' +
      UI.icon('user') + UI.esc(I18N.t('Log in again')) + '</button></div></div>';
  }


  function decorateExpiredCards(main) {
    (Store.get().accounts || []).forEach((acct) => {
      if (!acct.session_expired) return;
      const head = main.querySelector('[data-toggle-account="' + acct.id + '"]');
      const card = head && head.closest('.acct-card');
      if (!card || card.querySelector('.tag-expired')) return;
      const title = card.querySelector('.acct-title');
      if (title) title.insertAdjacentHTML('afterend',
        '<span class="tag tag-expired">' + UI.esc(I18N.t('Session expired')) + '</span>');
      const inner = card.querySelector('.acct-body-inner');
      if (inner) inner.insertAdjacentHTML('afterbegin', expiredRow(acct));
    });
  }

  function slotInfo(acct) {
    const limits = acct.limits || {};
    const used = limits.current_google_accounts != null
      ? limits.current_google_accounts
      : (acct.connections || []).length;
    const max = limits.max_google_accounts;
    return { used: used, max: max, full: max != null && used >= max };
  }

  function checkedLabel(acct) {
    if (!acct.last_checked) return I18N.t('Not checked yet');
    const d = new Date(acct.last_checked);
    if (isNaN(d.getTime())) return I18N.t('Last checked') + ' ' + acct.last_checked;
    return I18N.t('Last checked') + ' ' + d.toLocaleString();
  }

  function accountCard(acct, withRemove, opts) {
    opts = opts || {};
    const slot = slotInfo(acct);
    const id = String(acct.id);
    const acctEmail = String(acct.email || acct.id || '');
    const all = acct.connections || [];
    const q = String(opts.query || '').trim().toLowerCase();
    const acctHit = !!q && acctEmail.toLowerCase().includes(q);
    const rows = q && !acctHit
      ? all.filter((row) => String(row.email || '').toLowerCase().includes(q))
      : all;
    const open = q ? true : !isCollapsed(id);
    const slotText = slot.max != null
      ? slot.used + ' / ' + slot.max + ' ' + I18N.t('Gmail slots used')
      : String(rows.length);
    const gmailRows = rows.length
      ? rows.map((row) => {
          const email = row.email || '';
          const status = String(row.status || '-');
          const ok = status.toLowerCase() === 'active' || status.toLowerCase() === 'connected';
          const conn = String(row.connectionId || '');
          const initial = (email.trim().charAt(0) || '?').toUpperCase();
          return '<div class="acct-row">' +
            '<span class="acct-ava" aria-hidden="true">' + UI.esc(initial) + '</span>' +
            '<div class="acct-main">' +
              '<span class="acct-email">' + UI.esc(email || '-') + '</span>' +
              '<span class="acct-sub">' + UI.esc(I18N.t('Connected Gmail account')) + '</span>' +
            '</div>' +
            '<span class="acct-state' + (ok ? ' ok' : '') + '">' + UI.esc(status) + '</span>' +
            '<div class="acct-acts">' +
              '<button class="btn btn-sm" type="button" data-copy="' + UI.esc(email) + '" title="' + UI.esc(I18N.t('Copy')) + '" aria-label="' + UI.esc(I18N.t('Copy')) + '">' +
              UI.icon('copy', 'ico-sm') + '</button>' +
              '<button class="btn btn-sm btn-danger" type="button" data-disconnect-gmail="' + UI.esc(conn) + '" data-email="' + UI.esc(email) + '" data-account="' + UI.esc(acct.id) + '" title="' + UI.esc(I18N.t('Disconnect Gmail')) + '" aria-label="' + UI.esc(I18N.t('Disconnect Gmail')) + '">' +
              UI.icon('trash', 'ico-sm') + '</button>' +
            '</div>' +
          '</div>';
        }).join('')
      : '<div class="srow"><div class="d">' + UI.esc(I18N.t('No Gmail accounts connected')) + '</div></div>';
    return '<section class="panel lg acct-card" style="margin-bottom:20px">' +
      '<button class="acct-head" type="button" data-toggle-account="' + UI.esc(acct.id) + '"' +
        ' aria-expanded="' + (open ? 'true' : 'false') + '" aria-controls="acct-body-' + UI.esc(acct.id) + '">' +
        '<span class="acct-title">' + UI.esc(acctEmail) + '</span>' +
        '<span class="tag">' + UI.esc(slotText) + '</span>' +
        '<span class="acct-caret" aria-hidden="true">' + UI.icon('chevron', 'ico-sm') + '</span>' +
      '</button>' +
      '<div class="acct-body" id="acct-body-' + UI.esc(acct.id) + '" data-open="' + (open ? '1' : '0') + '">' +
        '<div class="acct-body-inner"' + (open ? '' : ' inert') + '>' +
          '<div class="srow quota-row"><div class="d">' + UI.esc(checkedLabel(acct)) + '</div>' +
            '<div class="v ctl">' +
              '<button class="btn btn-sm" type="button" data-refresh-account="' + UI.esc(acct.id) + '" title="' + UI.esc(I18N.t('Refresh')) + '" aria-label="' + UI.esc(I18N.t('Refresh')) + '">' +
                UI.icon('refresh', 'ico-sm') + UI.esc(I18N.t('Refresh')) + '</button>' +
              (withRemove
                ? '<button class="btn btn-sm btn-danger" type="button" data-remove-account="' + UI.esc(acct.id) + '" data-email="' + UI.esc(acct.email || '') + '">' +
                  UI.icon('trash', 'ico-sm') + UI.esc(I18N.t('Remove Today account')) + '</button>'
                : '') +
            '</div></div>' +
          gmailRows +
          '<div class="srow"><div><div class="d">' +
            UI.esc(slot.full ? I18N.t('Slots full') : I18N.t('Connect Gmail into this Today account')) +
          '</div></div>' +
          '<div class="v ctl">' +
            '<button class="btn btn-primary" type="button" data-connect-gmail="' + UI.esc(acct.id) + '"' +
              (slot.full ? ' disabled' : '') + '>' +
              UI.icon('plus') + UI.esc(I18N.t('Connect Gmail')) + '</button>' +
          '</div></div>' +
          '<div class="srow"><div class="d connect-box" id="connect-box-' + UI.esc(acct.id) + '">' +
            UI.esc(I18N.t('Connect Gmail to generate a sign in link.')) + '</div></div>' +
        '</div>' +
      '</div>' +
    '</section>';
  }

  function bindAccountCards(main) {
    main.querySelectorAll('[data-toggle-account]').forEach((button) => {
      button.addEventListener('click', () => {
        const id = button.getAttribute('data-toggle-account');
        const card = button.closest('.acct-card');
        const body = card && card.querySelector('.acct-body');
        if (!body) return;
        const open = button.getAttribute('aria-expanded') !== 'true';
        button.setAttribute('aria-expanded', open ? 'true' : 'false');
        body.dataset.open = open ? '1' : '0';
        const inner = body.querySelector('.acct-body-inner');
        if (inner) {
          if (open) inner.removeAttribute('inert');
          else inner.setAttribute('inert', '');
        }
        setCollapsed(id, !open);
      });
    });
    main.querySelectorAll('[data-copy]').forEach((button) => {
      button.addEventListener('click', () => {
        UI.copyText(button.getAttribute('data-copy'), button);
        UI.toast(I18N.t('Copied'), 'ok');
      });
    });
    decorateExpiredCards(main);
    main.querySelectorAll('[data-relogin-account]').forEach((button) => {
      button.addEventListener('click', () => {
        otpModal(null, button.getAttribute('data-relogin-account') || '');
      });
    });
    main.querySelectorAll('[data-refresh-account]').forEach((button) => {
      button.addEventListener('click', async () => {
        button.disabled = true;
        try {
          await GmailAPI.refreshAccount(button.getAttribute('data-refresh-account'));
          await Store.loadAccounts();
          UI.toast(I18N.t('Account refreshed'), 'ok');
          renderView();
        } catch (err) {
          button.disabled = false;
          await Store.loadAccounts();
          renderView();
          UI.toast(err.message, 'err');
        }
      });
    });
    main.querySelectorAll('[data-remove-account]').forEach((button) => {
      button.addEventListener('click', async () => {
        const email = button.getAttribute('data-email') || '';
        const yes = await UI.confirm({
          title: I18N.t('Remove Today account'),
          body: I18N.t('Remove this Today account and its saved session?') + ' ' + email,
          confirmText: I18N.t('Remove Today account'),
          danger: true,
        });
        if (!yes) return;
        try {
          await GmailAPI.removeAccount(button.getAttribute('data-remove-account'));
          await Store.loadAccounts();
          await Store.loadSession();
          UI.toast(I18N.t('Today account removed'), 'ok');
          renderView();
        } catch (err) {
          UI.toast(err.message, 'err');
        }
      });
    });
    main.querySelectorAll('[data-disconnect-gmail]').forEach((button) => {
      button.addEventListener('click', async () => {
        const conn = button.getAttribute('data-disconnect-gmail') || '';
        const email = button.getAttribute('data-email') || conn;
        const yes = await UI.confirm({
          title: I18N.t('Disconnect Gmail'),
          body: I18N.t('Remove this Gmail from the Today account?') + ' ' + email,
          confirmText: I18N.t('Confirm disconnect'),
          danger: true,
        });
        if (!yes) return;
        try {
          button.disabled = true;
          await GmailAPI.mailDirectDisconnect(conn, email, button.getAttribute('data-account'));
          await Store.loadAccounts();
          UI.toast(I18N.t('The Gmail connection was removed'), 'ok');
          renderView();
        } catch (err) {
          button.disabled = false;
          UI.toast(err.message, 'err');
        }
      });
    });
    main.querySelectorAll('[data-connect-gmail]').forEach((button) => {
      button.addEventListener('click', async () => {
        const accountId = button.getAttribute('data-connect-gmail');
        const box = document.getElementById('connect-box-' + accountId);
        try {
          const data = await GmailAPI.mailDirectConnect(accountId);
          box.innerHTML =
            '<div>' + UI.esc(I18N.t('Open this link and sign in with the Google account to connect:')) + '</div>' +
            '<div class="connect-actions">' +
              '<a class="btn btn-tinted" href="' + UI.esc(data.authorization_url) + '" target="_blank" rel="noreferrer">' + UI.icon('bolt2', 'ico-sm') + UI.esc(I18N.t('Open')) + '</a>' +
              '<button class="btn btn-sm" data-copy-link type="button" title="' + UI.esc(I18N.t('Copy')) + '" aria-label="' + UI.esc(I18N.t('Copy')) + '">' + UI.icon('copy', 'ico-sm') + '</button>' +
            '</div><div class="d" data-poll>' + UI.esc(I18N.t('Waiting for the sign in to finish')) + '</div>';
          box.querySelector('[data-copy-link]').addEventListener('click', (e) => {
            UI.copyText(data.authorization_url, e.currentTarget);
            UI.toast(I18N.t('Tunnel link copied'), 'ok');
          });
          let tries = 0;
          const poll = setInterval(async () => {
            tries += 1;
            if (tries > 72) {
              clearInterval(poll);
              return;
            }
            try {
              const status = await GmailAPI.mailDirectConnectStatus(data.state);
              const line = box.querySelector('[data-poll]');
              if (!line) {
                clearInterval(poll);
                return;
              }
              if (status.done && status.error_code) {
                clearInterval(poll);
                line.textContent = status.error_code + ' — ' + (status.error_message || '');
                UI.toast(status.error_code, 'err');
              } else if (status.done) {
                clearInterval(poll);
                line.textContent = status.email
                  ? I18N.t('Connected') + ' ' + status.email
                  : I18N.t('Connected');
                UI.toast(I18N.t('Connected'), 'ok');
                setCollapsed(accountId, false);
                await Store.loadAccounts();
                renderView();
              } else {
                line.textContent = I18N.t('Waiting for the sign in to finish') + ' (' + status.status + ')';
              }
            } catch (err) {
              clearInterval(poll);
            }
          }, 5000);
        } catch (err) {
          if (box) box.textContent = err.message;
          UI.toast(err.message, 'err');
        }
      });
    });
  }

  function accountsCardsHtml(withRemove, query) {
    const accounts = Store.get().accounts || [];
    if (!accounts.length) {
      return '<section class="panel lg"><div class="srow"><div class="d">' +
        UI.esc(I18N.t('No Today account yet')) + '</div></div></section>';
    }
    const q = String(query || '').trim().toLowerCase();
    const visible = accounts.filter((acct) => {
      if (!q) return true;
      const email = String(acct.email || acct.id || '').toLowerCase();
      if (email.includes(q)) return true;
      return (acct.connections || []).some((row) => String(row.email || '').toLowerCase().includes(q));
    });
    if (!visible.length) {
      return '<section class="panel lg"><div class="srow"><div class="d">' +
        UI.esc(I18N.t('No Gmail or Today account matches')) + '</div></div></section>';
    }
    return visible.map((acct) => accountCard(acct, withRemove, { query: q })).join('');
  }

  function gmailCounts(query) {
    const q = String(query || '').trim().toLowerCase();
    let total = 0;
    let shown = 0;
    (Store.get().accounts || []).forEach((acct) => {
      const acctHit = !!q && String(acct.email || acct.id || '').toLowerCase().includes(q);
      (acct.connections || []).forEach((row) => {
        total += 1;
        if (!q || acctHit || String(row.email || '').toLowerCase().includes(q)) shown += 1;
      });
    });
    return { total: total, shown: shown };
  }

  function renderDirect(main) {
    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>' + UI.esc(I18N.t('Direct')) + '</h1>' +
        '<p class="sub">' + UI.esc(I18N.t('All connected Today accounts and their Gmail, straight from the Today connector api.')) + '</p></div>' +
      '</header>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="srow search-row">' +
          '<div class="search-field">' +
            '<span class="search-ico" aria-hidden="true">' + UI.icon('search', 'ico-sm') + '</span>' +
            '<input class="input search-input" id="direct-search" type="text"' +
              ' placeholder="' + UI.esc(I18N.t('Search Gmail or Today account')) + '"' +
              ' aria-label="' + UI.esc(I18N.t('Search Gmail or Today account')) + '"' +
              ' autocomplete="off" autocapitalize="off" spellcheck="false"' +
              ' value="' + UI.esc(directQuery) + '">' +
            '<button class="search-clear" id="direct-search-clear" type="button"' +
              ' aria-label="' + UI.esc(I18N.t('Clear search')) + '"' + (directQuery ? '' : ' hidden') + '>' +
              UI.icon('x', 'ico-sm') + '</button>' +
          '</div>' +
          '<span class="tag" id="direct-search-count"></span>' +
        '</div>' +
        '<div class="srow"><div class="d">' +
          UI.esc(I18N.t('The list is cached on the server and only refreshed when something changes.')) +
        '</div></div>' +
      '</section>' +
      '<div id="direct-cards">' + accountsCardsHtml(true, directQuery) + '</div>';

    const input = document.getElementById('direct-search');
    const clear = document.getElementById('direct-search-clear');
    const cards = document.getElementById('direct-cards');
    const count = document.getElementById('direct-search-count');

    const updateCount = () => {
      const c = gmailCounts(directQuery);
      if (count) count.textContent = c.shown + ' / ' + c.total;
    };
    const paint = () => {
      cards.innerHTML = accountsCardsHtml(true, directQuery);
      bindAccountCards(cards);
      updateCount();
    };

    let timer = null;
    input.addEventListener('input', () => {
      directQuery = input.value;
      clear.hidden = !directQuery;
      clearTimeout(timer);
      timer = setTimeout(paint, 90);
    });
    clear.addEventListener('click', () => {
      directQuery = '';
      input.value = '';
      clear.hidden = true;
      paint();
      input.focus();
    });

    bindAccountCards(cards);
    updateCount();
  }

  function gmailOptions() {
    const options = [['', I18N.t('Pick a Gmail account')]];
    const seen = {};
    (Store.get().accounts || []).forEach((acct) => {
      (acct.connections || []).forEach((row) => {
        const email = String(row.email || '');
        const key = email.toLowerCase();
        if (!email || seen[key]) return;
        seen[key] = true;
        options.push([email, email]);
      });
    });
    return options;
  }

  function renderMail(main) {
    const s = Store.get();
    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>' + UI.esc(I18N.t('Mail')) + '</h1>' +
        '<p class="sub">' + UI.esc(I18N.t('Search and read Gmail through the connected Today account')) + '</p></div>' +
        '<div class="topbar-actions">' +
          '<button class="btn" data-act="mail-refresh">' + UI.icon('refresh') + UI.esc(I18N.t('Refresh')) + '</button>' +
        '</div>' +
      '</header>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Search')) + '</span>' +
          '<div class="v ctl">' + UI.sel('mail-model', modelOptions(), s.selectedModel) + '</div>' +
        '</div>' +
        '<div class="field-pair">' +
          UI.field('f-from', I18N.t('From'), '', { placeholder: I18N.t('Filter by sender') }) +
          UI.field('f-to', I18N.t('To'), '', { options: gmailOptions(), search: true }) +
        '</div>' +
        '<div class="field-pair">' +
          UI.field('f-limit', I18N.t('Limit'), '10', { type: 'number' }) +
        '</div>' +
        '<div class="btn-row">' +
          '<button class="btn" data-act="mail-all">' + UI.icon('mail') + UI.esc(I18N.t('List Gmail accounts')) + '</button>' +
          '<button class="btn btn-primary" data-act="mail-search">' + UI.icon('search') + UI.esc(I18N.t('Search inbox')) + '</button>' +
        '</div>' +
      '</section>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Messages')) + '</span>' +
          '<span class="tag" id="mail-count">0</span></div>' +
        '<div id="mail-list"><div class="srow"><div class="d">' + UI.esc(I18N.t('No emails found')) + '</div></div></div>' +
      '</section>' +
      '<section class="panel lg" id="mail-detail">' +
        '<div class="srow"><div class="d">' + UI.esc(I18N.t('Select an email')) + '</div></div>' +
      '</section>';

    paintMailList();
    document.getElementById('mail-model').addEventListener('change', (e) => pickModel(e.target.value));

    main.querySelector('[data-act="mail-refresh"]').addEventListener('click', async () => {
      await Store.loadSession();
      await Store.loadModels();
      renderView();
    });

    main.querySelector('[data-act="mail-search"]').addEventListener('click', searchMail);
    main.querySelector('[data-act="mail-all"]').addEventListener('click', listAllMail);
  }

  async function searchMail() {
    const value = (id) => (document.getElementById(id) || {}).value || '';
    const from = value('f-from').trim();
    const to = value('f-to').trim();
    if (!from || !to) {
      UI.toast(I18N.t('Fill both From and To'), 'warn');
      return;
    }
    const body = { from: from, to: to };
    body.limit = Number(value('f-limit') || 10);
    const box = document.getElementById('mail-list');
    const count = document.getElementById('mail-count');
    if (count) count.textContent = '...';
    if (box) box.innerHTML = '<div class="srow"><div class="d">' + UI.esc(I18N.t('Loading')) + '</div></div>';
    try {
      const data = await GmailAPI.call('POST', '/api/mail/inbox', body);
      const items = data.messages || [];
      Store.set({ messages: items, selected: null });
      paintMailList();
    } catch (err) {
      if (count) count.textContent = '0';
      if (box) box.innerHTML = '<div class="srow"><div class="d">' + UI.esc(err.message) + '</div></div>';
      UI.toast(err.message, 'err');
    }
  }

  async function listAllMail() {
    const box = document.getElementById('mail-list');
    const count = document.getElementById('mail-count');
    if (count) count.textContent = '...';
    if (box) box.innerHTML = '<div class="srow"><div class="d">' + UI.esc(I18N.t('Loading')) + '</div></div>';
    try {
      const data = await GmailAPI.call('POST', '/api/mail/list', {});
      const accounts = data.gmail_accounts || [];
      if (count) count.textContent = String(accounts.length);
      if (!accounts.length) {
        box.innerHTML = '<div class="srow"><div class="d">' + UI.esc(I18N.t('No emails found')) + '</div></div>';
        return;
      }
      box.innerHTML = accounts.map((account) => {
        const email = String(account || '');
        const initial = (email.trim().charAt(0) || '?').toUpperCase();
        return '<div class="acct-row">' +
          '<span class="acct-ava" aria-hidden="true">' + UI.esc(initial) + '</span>' +
          '<div class="acct-main">' +
            '<span class="acct-email">' + UI.esc(email || '-') + '</span>' +
            '<span class="acct-sub">' + UI.esc(I18N.t('Connected Gmail account')) + '</span>' +
          '</div>' +
          '<div class="acct-acts">' +
            '<button class="btn btn-sm" type="button" data-copy="' + UI.esc(email) + '" title="' + UI.esc(I18N.t('Copy')) + '" aria-label="' + UI.esc(I18N.t('Copy')) + '">' +
            UI.icon('copy', 'ico-sm') + '</button>' +
          '</div>' +
        '</div>';
      }).join('');
      box.querySelectorAll('[data-copy]').forEach((button) => {
        button.addEventListener('click', () => {
          UI.copyText(button.getAttribute('data-copy'), button);
          UI.toast(I18N.t('Copied'), 'ok');
        });
      });
    } catch (err) {
      if (count) count.textContent = '0';
      if (box) box.innerHTML = '<div class="srow"><div class="d">' + UI.esc(err.message) + '</div></div>';
      UI.toast(err.message, 'err');
    }
  }

  function paintMailList() {
    const s = Store.get();
    const box = document.getElementById('mail-list');
    const count = document.getElementById('mail-count');
    if (!box) return;
    if (count) count.textContent = String(s.messages.length);
    if (!s.messages.length) {
      box.innerHTML = '<div class="srow"><div class="d">' + UI.esc(I18N.t('No emails found')) + '</div></div>';
      return;
    }
    const selId = s.selected && s.selected.id;
    box.innerHTML = s.messages.map((item) => {
      const from = item.from || '(unknown)';
      const initial = (from.trim().charAt(0) || '?').toUpperCase();
      const isSel = selId && item.id === selId;
      return '<button class="mail-item' + (isSel ? ' is-sel' : '') + '" type="button" data-mail="' + UI.esc(item.id) + '">' +
        '<span class="mail-ava" aria-hidden="true">' + UI.esc(initial) + '</span>' +
        '<span class="mail-body">' +
          '<span class="mail-top">' +
            '<span class="mail-from">' + UI.esc(from) + '</span>' +
            '<span class="mail-date">' + UI.esc(item.date || '') + '</span>' +
          '</span>' +
          '<span class="mail-sub">' + UI.esc(item.subject || '(no subject)') + '</span>' +
          (item.snippet ? '<span class="mail-snip">' + UI.esc(item.snippet) + '</span>' : '') +
        '</span>' +
        UI.icon('chevron', 'ico-sm') +
      '</button>';
    }).join('');
    box.querySelectorAll('[data-mail]').forEach((btn) => {
      btn.addEventListener('click', () => loadMail(btn.dataset.mail));
    });
  }

  async function loadMail(id) {
    const detail = document.getElementById('mail-detail');
    if (!detail) return;
    detail.innerHTML = '<div class="srow"><div class="d">' + UI.esc(I18N.t('Loading')) + '</div></div>';
    try {
      const data = await GmailAPI.mailGet(id);
      const mail = data.message || {};
      Store.set({ selected: mail });
      paintMailList();
      paintMailDetail(mail);
    } catch (err) {
      detail.innerHTML = '<div class="srow"><div class="d">' + UI.esc(err.message) + '</div></div>';
      UI.toast(err.message, 'err');
    }
  }

  function paintMailDetail(mail) {
    const detail = document.getElementById('mail-detail');
    if (!detail) return;
    const kv = (label, value) =>
      '<div class="srow"><div><div class="k">' + UI.esc(label) + '</div></div>' +
      '<div class="v">' + UI.esc(value == null || value === '' ? '-' : value) + '</div></div>';
    detail.innerHTML =
      '<div class="panel-head"><span class="detail-title">' + UI.esc(mail.subject || '(no subject)') + '</span>' +
        '<span class="tag">' + (mail.truncated ? UI.esc(I18N.t('Truncated')) : UI.esc(I18N.t('full'))) + '</span></div>' +
      kv(I18N.t('From'), mail.from) +
      kv(I18N.t('To'), mail.to) +
      (mail.cc ? kv('Cc', mail.cc) : '') +
      kv(I18N.t('Date'), mail.date) +
      kv(I18N.t('Attachments'), (mail.attachments || []).join(', ')) +
      '<pre class="code detail-body">' + UI.esc(mail.body_text || '') + '</pre>';
  }

  function formatSize(bytes) {
    if (bytes == null) return '';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    return (bytes / 1024 / 1024).toFixed(2) + ' MB';
  }

  function pwField(id, label, placeholder, autocomplete) {
    return '<div class="field"><label for="' + id + '">' + UI.esc(label) + '</label>' +
      '<div class="pw"><input class="input" id="' + id + '" type="password" placeholder="' + UI.esc(placeholder || '') + '"' +
        ' autocomplete="' + UI.esc(autocomplete || 'off') + '" spellcheck="false" autocapitalize="off">' +
        '<button class="pw-eye" type="button" data-eye="' + id + '" aria-label="' + UI.esc(I18N.t('Show password')) + '" aria-pressed="false">' +
        UI.icon('eye') + '</button></div></div>';
  }

  function bindPasswordEyes(main) {
    main.querySelectorAll('[data-eye]').forEach((button) => {
      button.addEventListener('click', () => {
        const input = document.getElementById(button.getAttribute('data-eye'));
        if (!input) return;
        const show = input.type === 'password';
        input.type = show ? 'text' : 'password';
        button.innerHTML = UI.icon(show ? 'eyeOff' : 'eye');
        button.setAttribute('aria-pressed', String(show));
        button.setAttribute('aria-label', I18N.t(show ? 'Hide password' : 'Show password'));
        input.focus({ preventScroll: true });
      });
    });
  }

  function bindBackup(main) {
    bindPasswordEyes(main);

    const drop = document.getElementById('restore-drop');
    const fileInput = document.getElementById('restore-file');
    const clearBtn = document.getElementById('restore-clear');
    const ico = document.getElementById('restore-drop-ico');
    const title = document.getElementById('restore-drop-title');
    const sub = document.getElementById('restore-drop-sub');
    let restoreFile = null;

    const setFile = (file) => {
      if (!drop) return;
      if (!file) {
        restoreFile = null;
        drop.classList.remove('has-file');
        if (clearBtn) clearBtn.hidden = true;
        if (ico) ico.innerHTML = UI.icon('upload');
        if (title) title.textContent = I18N.t('Drag and drop the backup file here');
        if (sub) sub.textContent = I18N.t('or click to browse for a .json backup');
        return;
      }
      if (!/\.json$/i.test(file.name || '') && file.type !== 'application/json') {
        UI.toast(I18N.t('Choose a .json backup file'), 'warn');
        return;
      }
      restoreFile = file;
      drop.classList.add('has-file');
      if (clearBtn) clearBtn.hidden = false;
      if (ico) ico.innerHTML = UI.icon('file');
      if (title) title.textContent = file.name;
      if (sub) sub.textContent = formatSize(file.size) + ' · ' + I18N.t('Click to replace');
    };

    if (drop && fileInput) {
      drop.addEventListener('click', (e) => {
        if (e.target === fileInput || e.target.closest('.drop-clear')) return;
        fileInput.click();
      });
      drop.addEventListener('keydown', (e) => {
        if (e.target !== drop) return;
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          fileInput.click();
        }
      });
      fileInput.addEventListener('change', () => setFile(fileInput.files && fileInput.files[0]));
      if (clearBtn) {
        clearBtn.addEventListener('click', (e) => {
          e.stopPropagation();
          fileInput.value = '';
          setFile(null);
        });
      }
      const enter = (e) => {
        e.preventDefault();
        e.stopPropagation();
        drop.classList.add('is-over');
      };
      const leave = (e) => {
        if (e.relatedTarget && drop.contains(e.relatedTarget)) return;
        drop.classList.remove('is-over');
      };
      drop.addEventListener('dragenter', enter);
      drop.addEventListener('dragover', enter);
      drop.addEventListener('dragleave', leave);
      drop.addEventListener('drop', (e) => {
        e.preventDefault();
        e.stopPropagation();
        drop.classList.remove('is-over');
        const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
        if (file) setFile(file);
      });
      if (!window.__tgDropGuard) {
        window.__tgDropGuard = true;
        window.addEventListener('dragover', (e) => e.preventDefault());
        window.addEventListener('drop', (e) => e.preventDefault());
      }
    }

    const backupDownload = main.querySelector('[data-act="backup-download"]');
    if (backupDownload) {
      backupDownload.addEventListener('click', async () => {
        const password = (document.getElementById('backup-password') || {}).value || '';
        const repeat = (document.getElementById('backup-password-repeat') || {}).value || '';
        if (password.length < 8) {
          UI.toast(I18N.t('Backup password needs at least 8 characters'), 'warn');
          return;
        }
        if (password !== repeat) {
          UI.toast(I18N.t('Passwords do not match'), 'warn');
          return;
        }
        backupDownload.disabled = true;
        try {
          const data = await GmailAPI.createBackup(password);
          const blob = new Blob([JSON.stringify(data.backup, null, 2)], { type: 'application/json' });
          const url = URL.createObjectURL(blob);
          const link = document.createElement('a');
          link.href = url;
          link.download = data.filename || 'todayai-mail-backup.json';
          document.body.appendChild(link);
          link.click();
          link.remove();
          setTimeout(() => URL.revokeObjectURL(url), 4000);
          UI.toast(I18N.t('Backup downloaded'), 'ok');
        } catch (err) {
          UI.toast(err.message, 'err');
        }
        backupDownload.disabled = false;
      });
    }

    const backupRestore = main.querySelector('[data-act="backup-restore"]');
    if (backupRestore) {
      backupRestore.addEventListener('click', async () => {
        const file = restoreFile || (fileInput && fileInput.files && fileInput.files[0]);
        if (!file) {
          UI.toast(I18N.t('Choose a backup file first'), 'warn');
          return;
        }
        const password = (document.getElementById('restore-password') || {}).value || '';
        if (!password) {
          UI.toast(I18N.t('Enter the backup password'), 'warn');
          return;
        }
        const yes = await UI.confirm({
          title: I18N.t('Restore and replace current accounts?'),
          body: I18N.t('Restore replaces the current Today accounts and sessions.') + ' ' +
            I18N.t('If the backup password is forgotten, the backup cannot be opened.'),
          confirmText: I18N.t('Restore backup'),
          danger: true,
        });
        if (!yes) return;
        backupRestore.disabled = true;
        try {
          const text = await file.text();
          let backup;
          try { backup = JSON.parse(text); } catch (err) { backup = text; }
          await GmailAPI.restoreBackup(password, backup);
          await Store.loadSession();
          await Store.loadAccounts();
          await Store.loadModels();
          UI.toast(I18N.t('Backup restored'), 'ok');
          renderView();
        } catch (err) {
          backupRestore.disabled = false;
          UI.toast(err.message, 'err');
        }
      });
    }
  }

  function renderAccount(main) {
    const s = Store.get();
    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>' + UI.esc(I18N.t('Account')) + '</h1>' +
        '<p class="sub">' + UI.esc(I18N.t('Back up or restore this machine and manage the Today session.')) + '</p></div>' +
        '<div class="topbar-actions">' +
          '<button class="btn btn-primary" data-act="add-account">' + UI.icon('plus') + UI.esc(I18N.t('Add Today account')) + '</button>' +
        '</div>' +
      '</header>' +
      '<section class="panel lg backup-panel" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Backup and restore')) + '</span>' +
          '<span class="tag">' + UI.esc(I18N.t('Encrypted')) + '</span></div>' +
        '<div class="backup-body">' +
          '<div class="backup-block">' +
            '<div class="bb-head">' +
              '<span class="bb-ico">' + UI.icon('download') + '</span>' +
              '<div><div class="bb-title">' + UI.esc(I18N.t('Download backup')) + '</div>' +
                '<div class="bb-sub">' + UI.esc(I18N.t('Create an encrypted file of every Today account and session.')) + '</div></div>' +
            '</div>' +
            '<div class="bb-fields two">' +
              pwField('backup-password', I18N.t('Backup password'), '', 'new-password') +
              pwField('backup-password-repeat', I18N.t('Repeat backup password'), '', 'new-password') +
            '</div>' +
            '<div class="bb-foot">' +
              '<span class="bb-note">' + UI.esc(I18N.t('At least 8 characters. Without it the backup cannot be opened.')) + '</span>' +
              '<button class="btn btn-primary" type="button" data-act="backup-download">' + UI.icon('download') + UI.esc(I18N.t('Download backup')) + '</button>' +
            '</div>' +
          '</div>' +
          '<div class="backup-block">' +
            '<div class="bb-head">' +
              '<span class="bb-ico">' + UI.icon('upload') + '</span>' +
              '<div><div class="bb-title">' + UI.esc(I18N.t('Restore backup')) + '</div>' +
                '<div class="bb-sub">' + UI.esc(I18N.t('Replace the current Today accounts and sessions with this file.')) + '</div></div>' +
            '</div>' +
            '<div class="drop" id="restore-drop" role="button" tabindex="0" aria-label="' + UI.esc(I18N.t('Drag and drop the backup file here')) + '">' +
              '<input class="drop-input" id="restore-file" type="file" accept=".json,application/json" tabindex="-1" aria-hidden="true">' +
              '<span class="drop-ico" id="restore-drop-ico">' + UI.icon('upload') + '</span>' +
              '<span class="drop-title" id="restore-drop-title">' + UI.esc(I18N.t('Drag and drop the backup file here')) + '</span>' +
              '<span class="drop-sub" id="restore-drop-sub">' + UI.esc(I18N.t('or click to browse for a .json backup')) + '</span>' +
              '<button class="drop-clear" id="restore-clear" type="button" hidden aria-label="' + UI.esc(I18N.t('Remove file')) + '">' + UI.icon('x', 'ico-sm') + '</button>' +
            '</div>' +
            '<div class="bb-fields one">' +
              pwField('restore-password', I18N.t('Backup password'), '', 'current-password') +
            '</div>' +
            '<div class="bb-foot">' +
              '<span class="bb-note">' + UI.esc(I18N.t('Restoring replaces the current accounts on this machine.')) + '</span>' +
              '<button class="btn btn-danger" type="button" data-act="backup-restore">' + UI.icon('refresh') + UI.esc(I18N.t('Restore backup')) + '</button>' +
            '</div>' +
          '</div>' +
        '</div>' +
      '</section>' +
      '<section class="panel lg">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Session')) + '</span>' +
          '<span class="state' + (s.session.connected ? '' : ' cool') + '">' +
          UI.esc(s.session.connected ? I18N.t('Connected') : I18N.t('Not connected yet')) + '</span></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Tunnel')) + '</div>' +
          '<div class="d">' + UI.esc(I18N.t('One Today account only. The session cookie is stored on the server.')) + '</div></div>' +
          '<div class="v">' + (s.session.tunnel
            ? '<div class="link-copy"><a class="btn btn-sm site-link" href="' + UI.esc(s.session.tunnel.url) + '" target="_blank" rel="noopener noreferrer">' +
              UI.esc(s.session.tunnel.url) + '</a>' +
              '<button class="btn btn-sm" id="account-copy-link" type="button" title="' + UI.esc(I18N.t('Copy')) + '">' + UI.icon('copy', 'ico-sm') + '</button></div>'
            : '-') + '</div></div>' +
        (s.session.connected
          ? '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Remove all Today accounts')) + '</div></div>' +
            '<div class="v ctl"><button class="btn btn-danger" data-act="disconnect-all">' + UI.icon('x') + UI.esc(I18N.t('Disconnect')) + '</button></div></div>'
          : '') +
      '</section>';

    main.querySelector('[data-act="add-account"]').addEventListener('click', () => otpModal(null));
    const disconnectAll = main.querySelector('[data-act="disconnect-all"]');
    if (disconnectAll) disconnectAll.addEventListener('click', disconnectSession);
    const accountCopy = document.getElementById('account-copy-link');
    if (accountCopy) {
      accountCopy.addEventListener('click', () => {
        UI.copyText((s.session.tunnel && s.session.tunnel.url) || '', accountCopy);
        UI.toast(I18N.t('Tunnel link copied'), 'ok');
      });
    }
    bindBackup(main);
  }

  const SAMPLES = [
    {
      id: 'doc-session', method: 'GET', path: '/api/session',
      title: 'Session status',
      body: '',
      curl: 'curl ' + location.origin + '/api/session',
      note: 'Shows whether a Today account is connected, how many, and the active tunnel link.',
      resp: '{\n  "ok": true,\n  "connected": false,\n  "email": "",\n  "tunnel": null\n}',
    },
    {
      id: 'doc-list', method: 'POST', path: '/api/mail/list',
      title: 'List Gmail accounts',
      body: '{}',
      curl: 'curl -X POST ' + location.origin + '/api/mail/list \\\n  -H "Content-Type: application/json" \\\n  -d \'{}\'',
      note: 'Returns every Gmail account from every Today account, answered from the cached account map.',
      resp: '{\n  "ok": true,\n  "gmail_accounts": [\n    "you@gmail.com",\n    "other@gmail.com"\n  ]\n}',
    },
    {
      id: 'doc-inbox', method: 'POST', path: '/api/mail/inbox',
      title: 'Inbox by sender',
      body: '{\n  "from": "name@gmail.com",\n  "to": "you@gmail.com",\n  "limit": 10\n}',
      curl: 'curl -X POST ' + location.origin + '/api/mail/inbox \\\n  -H "Content-Type: application/json" \\\n  -d \'{\n  "from": "name@gmail.com",\n  "to": "you@gmail.com",\n  "limit": 10\n}\'',
      note: 'Returns the newest emails from one sender to one recipient inbox, up to limit. Both from and to are required: from is who sent it, to is whose Gmail is being read. If there are fewer emails than the limit, all of them are returned. limit is clamped to 25.',
      resp: '{\n  "ok": true,\n  "messages": [\n    {\n      "id": "",\n      "from": "name@gmail.com",\n      "to": "you@gmail.com",\n      "subject": "",\n      "date": "",\n      "snippet": "",\n      "unread": false\n    }\n  ]\n}',
    },
  ];

  function dots(method) {
    return (
      '<span class="traffic" aria-hidden="true">' +
      '<span class="tl tl-r"></span><span class="tl tl-y"></span><span class="tl tl-g"></span>' +
      '</span>' +
      '<span class="traffic-method">' + UI.esc(method) + '</span>'
    );
  }

  function block(id, label, text, kind) {
    return (
      '<div class="codebox" data-box="' + UI.esc(id) + '">' +
        '<div class="codebox-top">' + dots(kind) +
          '<span class="codebox-label">' + UI.esc(label) + '</span>' +
          '<span class="codebox-acts">' +
            '<button class="btn btn-sm" data-copy="' + UI.esc(id) + '">' + UI.esc(I18N.t('Copy')) + '</button>' +
          '</span>' +
        '</div>' +
        '<pre class="code" id="code-' + UI.esc(id) + '">' + UI.esc(text) + '</pre>' +
      '</div>'
    );
  }

  function docCard(sample, index) {
    return (
      '<article class="doc-card" data-id="' + UI.esc(sample.id) + '" style="--i:' + (index || 0) + '">' +
        '<header class="doc-head">' +
          '<h3>' + UI.esc(sample.title) + '</h3>' +
          '<span class="pill">' + UI.esc(sample.method) + ' ' + UI.esc(sample.path) + '</span>' +
        '</header>' +
        '<p class="doc-note">' + UI.esc(sample.note) + '</p>' +
        block(sample.id, 'request', sample.curl, sample.method) +
        block(sample.id + ' resp', 'server response', sample.resp, sample.method) +
        '<div class="doc-acts">' +
          '<button class="btn btn-tinted" data-run="' + UI.esc(sample.id) + '">' + UI.esc(I18N.t('Run')) + '</button>' +
          '<span class="doc-status" data-status="' + UI.esc(sample.id) + '"></span>' +
        '</div>' +
        '<div class="doc-out" data-out="' + UI.esc(sample.id) + '" hidden>' +
          '<div class="codebox">' +
            '<div class="codebox-top">' + dots('') +
              '<span class="codebox-label">' + UI.esc(I18N.t('live response')) + '</span>' +
              '<span class="codebox-acts"><button class="btn btn-sm" data-copy="out-' + UI.esc(sample.id) + '">' + UI.esc(I18N.t('Copy')) + '</button></span>' +
            '</div>' +
            '<pre class="code" id="code-out-' + UI.esc(sample.id) + '"></pre>' +
          '</div>' +
        '</div>' +
      '</article>'
    );
  }

  function renderDocs(main) {
    main.innerHTML =
      '<header class="topbar"><div><h1>' + UI.esc(I18N.t('Docs')) + '</h1>' +
      '<p class="sub">' + UI.esc(I18N.t('REST endpoints with runnable examples')) + '</p></div></header>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Endpoints')) + '</span></div>' +
        '<div>' +
          '<div class="ep"><span class="m get">GET</span><span class="p">/</span><span class="d">' + UI.esc(I18N.t('This admin panel')) + '</span></div>' +
          '<div class="ep"><span class="m post">POST</span><span class="p">/api/login/otp</span><span class="d">' + UI.esc(I18N.t('Send a Today email login code')) + '</span></div>' +
          '<div class="ep"><span class="m post">POST</span><span class="p">/api/login/verify</span><span class="d">' + UI.esc(I18N.t('Verify the code and save the account session')) + '</span></div>' +
          '<div class="ep"><span class="m post">POST</span><span class="p">/api/mail/list</span><span class="d">' + UI.esc(I18N.t('List every email on the account')) + '</span></div>' +
          '<div class="ep"><span class="m post">POST</span><span class="p">/api/mail/inbox</span><span class="d">' + UI.esc(I18N.t('Newest emails from one sender')) + '</span></div>' +
          '<div class="ep"><span class="m get">GET</span><span class="p">/api/logs</span><span class="d">' + UI.esc(I18N.t('Recent request log entries')) + '</span></div>' +
          '<div class="ep"><span class="m get">GET</span><span class="p">/api/settings</span><span class="d">' + UI.esc(I18N.t('Read the active config and tunnel state')) + '</span></div>' +
        '</div>' +
      '</section>' +
      '<div class="doc-wrap" id="doc-wrap">' + SAMPLES.map(docCard).join('') + '</div>';

    const wrap = document.getElementById('doc-wrap');

    wrap.addEventListener('click', async (event) => {
      const copyBtn = event.target.closest('[data-copy]');
      if (copyBtn) {
        const pre = document.getElementById('code-' + copyBtn.getAttribute('data-copy'));
        if (pre) UI.copyText(pre.textContent, copyBtn);
        return;
      }
      const runBtn = event.target.closest('[data-run]');
      if (!runBtn) return;
      const id = runBtn.getAttribute('data-run');
      const sample = SAMPLES.filter((s) => s.id === id)[0];
      const status = document.querySelector('[data-status="' + id + '"]');
      const out = document.querySelector('[data-out="' + id + '"]');
      const pre = document.getElementById('code-out-' + id);
      runBtn.disabled = true;
      runBtn.textContent = I18N.t('Running');
      if (status) status.textContent = '';
      try {
        let body;
        if (sample.method === 'POST') {
          body = sample.body ? JSON.parse(sample.body) : {};
        }
        const started = performance.now();
        const data = await GmailAPI.runSample(sample, body);
        const ms = Math.round(performance.now() - started);
        if (status) {
          status.textContent = '200 in ' + ms + ' ms';
          status.className = 'doc-status ok';
        }
        if (out) out.hidden = false;
        if (pre) pre.textContent = JSON.stringify(data, null, 2);
      } catch (err) {
        if (status) {
          status.textContent = err.message;
          status.className = 'doc-status bad';
        }
        if (out) out.hidden = false;
        if (pre) pre.textContent = JSON.stringify(err.payload || { ok: false, error: err.message }, null, 2);
      } finally {
        runBtn.disabled = false;
        runBtn.textContent = I18N.t('Run');
      }
    });
  }

  function stamp(value) {
    const d = new Date(value);
    if (isNaN(d.getTime())) return UI.esc(String(value == null ? '' : value));
    const pad = (n) => String(n).padStart(2, '0');
    return pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':' + pad(d.getSeconds());
  }

  function renderLogs(main) {
    logSig = '';
    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>' + UI.esc(I18N.t('Request log')) + '</h1>' +
        '<p class="sub" id="log-sub">' + UI.esc(I18N.t('Reading the last calls')) + '</p></div>' +
        '<div class="topbar-actions">' +
          '<button class="btn" data-act="log-refresh">' + UI.icon('refresh') + UI.esc(I18N.t('Refresh')) + '</button>' +
          '<button class="btn btn-ghost" data-act="log-clear">' + UI.icon('trash') + UI.esc(I18N.t('Clear')) + '</button>' +
        '</div>' +
      '</header>' +
      '<section class="panel lg">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Request log')) + '</span></div>' +
        '<div class="log-head"><span>' + UI.esc(I18N.t('time')) + '</span><span>' + UI.esc(I18N.t('method')) + '</span>' +
          '<span>' + UI.esc(I18N.t('path')) + '</span><span>' + UI.esc(I18N.t('note')) + '</span>' +
          '<span>' + UI.esc(I18N.t('status')) + '</span><span>ms</span><span></span><span></span></div>' +
        '<div class="logs" id="logs"><div class="srow"><div class="d">' + UI.esc(I18N.t('Loading')) + '</div></div></div>' +
      '</section>';

    main.querySelector('[data-act="log-refresh"]').addEventListener('click', loadLogs);
    main.querySelector('[data-act="log-clear"]').addEventListener('click', async () => {
      try {
        await GmailAPI.clearLogs();
        UI.toast(I18N.t('Clear'), 'ok');
        logSig = '';
        loadLogs();
      } catch (err) {
        UI.toast(err.message, 'err');
      }
    });

    loadLogs();
    clearInterval(logTimer);
    logTimer = setInterval(() => {
      if (Store.get().view === 'logs') loadLogs();
      else clearInterval(logTimer);
    }, 5000);
  }

  async function loadLogs() {
    const box = document.getElementById('logs');
    if (!box) return;
    try {
      const out = await GmailAPI.listLogs(200);
      const items = out.logs || [];
      const sub = document.getElementById('log-sub');
      if (sub) sub.textContent = I18N.t(items.length + ' of 200');
      const sig = items.map((e) => String(e.time) + e.path + e.status).join('|');
      const first = logSig === '';
      const unchanged = !first && sig === logSig;
      logSig = sig;
      if (unchanged) return;
      if (!items.length) {
        box.innerHTML = '<div class="empty"><div class="empty-ico">' + UI.icon('clock') + '</div>' +
          '<h3>' + UI.esc(I18N.t('Nothing yet')) + '</h3><p>' + UI.esc(I18N.t('No logs yet')) + '</p></div>';
        return;
      }
      box.classList.toggle('stagger', first);
      box.classList.remove('logs-in');
      void box.offsetWidth;
      box.classList.add('logs-in');
      box.innerHTML = items.map((e, i) => {
        const cls = Number(e.status) === 200 ? 'ok' : Number(e.status) >= 500 ? 'bad' : 'warn';
        return '<div class="logrow" style="--i:' + Math.min(i, 14) + '">' +
          '<span class="lt">' + UI.esc(String(e.time == null ? '' : e.time)) + '</span>' +
          '<span class="lk">' + UI.esc(e.method) + '</span>' +
          '<span class="lr">' + UI.esc(e.path) + '</span>' +
          '<span class="lm">' + UI.esc(e.note) + '</span>' +
          '<span class="ls ' + cls + '">' + UI.esc(String(e.status)) + '</span>' +
          '<span class="ln">' + UI.esc(String(e.ms == null ? 0 : e.ms)) + '</span>' +
          '<span></span><span></span>' +
          '</div>';
      }).join('');
    } catch (err) {
      UI.toast(err.message, 'err');
    }
  }

  function renderSettings(main) {
    const s = Store.get();
    const cfg = s.settings ? s.settings.config : null;
    main.innerHTML =
      '<header class="topbar"><div><h1>' + UI.esc(I18N.t('Settings')) + '</h1>' +
      '<p class="sub">' + UI.esc(I18N.t('Appearance, session and runtime')) + '</p></div></header>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('General')) + '</span></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Appearance')) + '</div>' +
          '<div class="d">' + UI.esc(I18N.t('Select the display theme of the application.')) + '</div></div>' +
          '<div class="v ctl"><div class="seg" id="pref-theme" role="group" aria-label="' + UI.esc(I18N.t('Interface theme')) + '">' +
            '<span class="seg-thumb" aria-hidden="true"></span>' +
            '<button type="button" data-theme-set="light" aria-pressed="' + String(Prefs.theme === 'light') + '">' + UI.esc(I18N.t('Light')) + '</button>' +
            '<button type="button" data-theme-set="dark" aria-pressed="' + String(Prefs.theme === 'dark') + '">' + UI.esc(I18N.t('Dark')) + '</button>' +
          '</div></div></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Language')) + '</div>' +
          '<div class="d">' + UI.esc(I18N.t('Interface language. Applies right away.')) + '</div></div>' +
          '<div class="v ctl">' + UI.sel('pref-lang', I18N.LANGS, Prefs.locale, 'lang-sel') + '</div></div>' +
      '</section>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Session')) + '</span></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Connected account')) + '</div></div>' +
          '<div class="v">' + UI.esc(s.session.email || '-') + '</div></div>' +
        (s.session.tunnel
          ? '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Public link')) + '</div>' +
            '<div class="d">' + UI.esc(I18N.t('A cloudflare tunnel is live.')) + '</div></div>' +
            '<div class="v ctl"><div class="link-copy"><span class="link-text">' + UI.esc(s.session.tunnel.url) + '</span>' +
            '<button class="btn btn-sm" id="copy-link" type="button">' + UI.esc(I18N.t('Copy')) + '</button></div></div></div>'
          : '') +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Model')) + '</div>' +
          '<div class="d">' + UI.esc(I18N.t('Active model')) + '</div></div>' +
          '<div class="v ctl">' + UI.sel('set-model', modelOptions(), s.selectedModel) + '</div></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Origin')) + '</div>' +
          '<div class="d">' + UI.esc(I18N.t('Requests stay on the same origin')) + '</div></div>' +
          '<div class="v">' + UI.esc(location.origin) + '</div></div>' +
      '</section>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('Runtime config')) + '</span></div>' +
        '<pre class="code">' + UI.esc(cfg ? JSON.stringify(cfg, null, 2) : I18N.t('Not available')) + '</pre>' +
      '</section>' +
      '<section class="panel lg">' +
        '<div class="panel-head"><span class="ph-title">' + UI.esc(I18N.t('About')) + '</span></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Version')) + '</div>' +
          '<div class="d">Today Gmail</div></div>' +
          '<div class="v">' + UI.esc(s.settings ? s.settings.version : '-') + '</div></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Today build')) + '</div></div>' +
          '<div class="v">' + UI.esc(cfg && cfg.today ? cfg.today.app_build : '-') + '</div></div>' +
        '<div class="srow"><div><div class="k">' + UI.esc(I18N.t('Today version')) + '</div></div>' +
          '<div class="v">' + UI.esc(cfg && cfg.today ? cfg.today.app_version : '-') + '</div></div>' +
      '</section>';

    const copyLink = document.getElementById('copy-link');
    if (copyLink) {
      copyLink.addEventListener('click', () => {
        UI.copyText((s.session.tunnel && s.session.tunnel.url) || '', copyLink);
        UI.toast(I18N.t('Tunnel link copied'), 'ok');
      });
    }

    const themeSeg = document.getElementById('pref-theme');
    themeSeg.addEventListener('click', (e) => {
      const hit = e.target.closest('[data-theme-set]');
      if (!hit) return;
      Prefs.setTheme(hit.dataset.themeSet);
      themeSeg.querySelectorAll('[data-theme-set]').forEach((b) => {
        b.setAttribute('aria-pressed', String(b.dataset.themeSet === Prefs.theme));
      });
      UI.moveSeg();
    });
    UI.moveSeg();

    const langSel = document.getElementById('pref-lang');
    langSel.addEventListener('change', () => {
      Prefs.setLocale(langSel.value);
      mountShell();
    });

    document.getElementById('set-model').addEventListener('change', (e) => pickModel(e.target.value));
  }

  async function boot() {
    I18N.set(Prefs.locale);
    I18N.start();
    await Store.loadSession();
    await Store.loadAccounts();
    await Store.loadModels();
    await Store.loadSettings();
    mountShell();
  }

  boot();
})();
