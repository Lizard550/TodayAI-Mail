const UI = (() => {
  const ICONS = {
    mail: '<rect x="3.5" y="5.5" width="17" height="13" rx="2.6"/><path d="M4.4 7.4 12 13l7.6-5.6"/>',
    user: '<circle cx="12" cy="8.4" r="3.6"/><path d="M4.8 20c1.4-3.6 4-5.4 7.2-5.4s5.8 1.8 7.2 5.4"/>',
    code: '<path d="M9.2 7.4 4.6 12l4.6 4.6M14.8 7.4 19.4 12l-4.6 4.6"/>',
    clock: '<circle cx="12" cy="12" r="8.6"/><path d="M12 7.6V12l3 1.9"/>',
    sliders: '<path d="M4 8h9M17.5 8H20M4 16h3.5M12 16h8"/><circle cx="15.2" cy="8" r="2.1"/><circle cx="9.8" cy="16" r="2.1"/>',
    plus: '<path d="M12 5.5v13M5.5 12h13"/>',
    refresh: '<path d="M19.5 11a7.5 7.5 0 1 0-2.2 6.1"/><path d="M19.5 5v6h-6"/>',
    trash: '<path d="M4.5 7h15M9.5 7V4.6h5V7M6.8 7l1 12.4h8.4L17.2 7M10.2 10.6v5.6M13.8 10.6v5.6"/>',
    copy: '<rect x="9" y="9" width="10.5" height="11" rx="2.2"/><path d="M15 5.6A1.6 1.6 0 0 0 13.4 4H6.2A2.2 2.2 0 0 0 4 6.2v8.4A1.6 1.6 0 0 0 5.6 16"/>',
    check: '<path d="M5 12.4 9.6 17 19 7"/>',
    x: '<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>',
    bolt: '<path d="M13.2 3 5.5 13.8h4.9L10 21l7.6-10.9h-4.8L13.2 3z"/>',
    shield: '<path d="M12 3.2 19 6v5.4c0 4.5-2.9 7.9-7 9.4-4.1-1.5-7-4.9-7-9.4V6l7-2.8z"/>',
    search: '<circle cx="11" cy="11" r="6.2"/><path d="M19.8 19.8 15.7 15.7"/>',
    lock: '<rect x="5" y="10.2" width="14" height="9.8" rx="2.4"/><path d="M8.4 10.2V7.6a3.6 3.6 0 1 1 7.2 0v2.6"/>',
    alert: '<circle cx="12" cy="12" r="8.6"/><path d="M12 7.8v4.9M12 16.1h.01"/>',
    activity: '<path d="M3 12.5h3.8L9.3 6l4.2 12 2.2-5.5H21"/>',
    gauge: '<path d="M4.2 17.4a8.4 8.4 0 1 1 15.6 0"/><path d="M12 13.4 15.6 9.8"/>',
    paperclip: '<path d="M20.6 11.9 12 20.5a5.7 5.7 0 0 1-8-8l8.2-8.2a3.8 3.8 0 1 1 5.4 5.4l-8.2 8.2a1.9 1.9 0 0 1-2.7-2.7l7.6-7.6"/>',
    chevron: '<path d="M6.8 9.6 12 14.8l5.2-5.2"/>',
    external: '<path d="M13.6 4.8h5.6v5.6"/><path d="M19.2 4.8 11.4 12.6"/><path d="M17.6 13.8v4.4a1.8 1.8 0 0 1-1.8 1.8H6.6a1.8 1.8 0 0 1-1.8-1.8V9a1.8 1.8 0 0 1 1.8-1.8h4.4"/>',
  };

  function icon(name, cls) {
    const body = ICONS[name] || ICONS.mail;
    return (
      '<svg class="ico' + (cls ? ' ' + cls : '') + '" viewBox="0 0 24 24" fill="none" ' +
      'stroke="currentColor" stroke-width="1.6" stroke-linecap="round" ' +
      'stroke-linejoin="round" aria-hidden="true">' + body + '</svg>'
    );
  }

  const ESC_MAP = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

  function esc(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, (c) => ESC_MAP[c]);
  }

  function reduced() {
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  function toast(message, kind) {
    const host = document.getElementById('toasts');
    if (!host) return;
    const node = document.createElement('div');
    node.className = 'toast' + (kind ? ' ' + kind : '');
    const glyph = kind === 'ok' ? 'check' : kind === 'err' ? 'alert' : 'bolt';
    node.innerHTML = icon(glyph) + '<span>' + esc(message) + '</span>';
    host.appendChild(node);
    setTimeout(() => {
      node.classList.add('out');
      setTimeout(() => node.remove(), 240);
    }, 3400);
  }

  let openCount = 0;

  function modal(opts) {
    const scrim = document.createElement('div');
    scrim.className = 'scrim';

    const box = document.createElement('div');
    box.className = 'modal lg lg-pop';
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-modal', 'true');
    box.setAttribute('aria-labelledby', 'modal-title');
    box.setAttribute('tabindex', '-1');
    if (opts.width) box.style.maxWidth = opts.width + 'px';

    const head = document.createElement('div');
    head.className = 'modal-head';
    head.innerHTML =
      '<h2 id="modal-title">' + esc(opts.title) + '</h2>' +
      (opts.sub ? '<p>' + esc(opts.sub) + '</p>' : '');
    box.appendChild(head);

    if (opts.content) {
      const body = document.createElement('div');
      body.className = 'modal-body';
      body.innerHTML = opts.content;
      box.appendChild(body);
    }

    if (opts.footer) {
      const foot = document.createElement('div');
      foot.className = 'modal-foot';
      foot.innerHTML = opts.footer;
      box.appendChild(foot);
    }

    scrim.appendChild(box);
    document.body.appendChild(scrim);

    openCount += 1;
    document.body.classList.add('is-locked');

    const previous = document.activeElement;
    let closed = false;

    function focusables() {
      return box.querySelectorAll(
        'a[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),' +
        'textarea:not([disabled]),[tabindex]:not([tabindex="-1"])'
      );
    }

    function onKey(e) {
      if (e.key === 'Escape') {
        e.preventDefault();
        close();
        return;
      }
      if (e.key !== 'Tab') return;
      const f = focusables();
      if (!f.length) return;
      const first = f[0];
      const last = f[f.length - 1];
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first.focus();
      }
    }

    function close() {
      if (closed) return;
      closed = true;
      document.removeEventListener('keydown', onKey, true);
      scrim.classList.add('closing');
      setTimeout(() => {
        scrim.remove();
        openCount -= 1;
        if (openCount <= 0) {
          openCount = 0;
          document.body.classList.remove('is-locked');
        }
        if (opts.onClose) opts.onClose();
        if (previous && previous.focus) {
          try { previous.focus(); } catch (_) {}
        }
      }, 240);
    }

    document.addEventListener('keydown', onKey, true);
    scrim.addEventListener('mousedown', (e) => {
      if (e.target === scrim) close();
    });
    scrim.addEventListener('click', (e) => {
      if (e.target.closest('[data-close]')) close();
    });

    requestAnimationFrame(() => {
      let target = box.querySelector('input:not([type="hidden"]),select,textarea');
      if (!target) target = box.querySelector('.modal-foot .btn-primary,.modal-foot .btn-danger');
      (target || box).focus();
    });

    return { el: box, scrim, close };
  }

  function confirm(opts) {
    return new Promise((resolve) => {
      let settled = false;
      const m = modal({
        title: opts.title,
        sub: opts.body,
        width: 396,
        footer:
          '<button class="btn" data-close>' + esc(I18N.t('Cancel')) + '</button>' +
          '<button class="btn ' + (opts.danger ? 'btn-danger' : 'btn-primary') + '" data-yes>' +
          esc(opts.confirmText || I18N.t('Done')) + '</button>',
        onClose: () => {
          if (!settled) { settled = true; resolve(false); }
        },
      });
      m.el.querySelector('[data-yes]').addEventListener('click', () => {
        settled = true;
        m.close();
        resolve(true);
      });
    });
  }

  let selMenu = null;
  let selAnchor = null;

  function onSelScroll(e) {
    if (selMenu && selMenu.contains(e.target)) return;
    if (selAnchor && selAnchor.contains(e.target)) return;
    closeSel();
  }

  function closeSel() {
    if (selMenu) { selMenu.remove(); selMenu = null; }
    if (selAnchor) {
      selAnchor.setAttribute('aria-expanded', 'false');
      selAnchor = null;
    }
    document.removeEventListener('click', onSelOutside, true);
    document.removeEventListener('keydown', onSelKey, true);
    window.removeEventListener('scroll', onSelScroll, true);
    window.removeEventListener('resize', closeSel, true);
  }

  function onSelOutside(e) {
    if (!selMenu) return;
    if (selMenu.contains(e.target) || (selAnchor && selAnchor.contains(e.target))) return;
    closeSel();
  }

  function onSelKey(e) {
    if (!selMenu) return;
    const opts = Array.prototype.slice.call(selMenu.querySelectorAll('[data-i]'));
    const at = opts.indexOf(document.activeElement);
    if (e.key === 'Escape') { e.stopPropagation(); closeSel(); return; }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const next = e.key === 'ArrowDown'
        ? Math.min(opts.length - 1, at + 1)
        : Math.max(0, at < 0 ? opts.length - 1 : at - 1);
      if (opts[next]) opts[next].focus();
    }
  }

  function openSel(btn) {
    const wrap = btn.closest('.sel');
    const native = wrap && wrap.querySelector('select');
    if (!native) return;
    closeSel();

    const node = document.createElement('div');
    node.className = 'menu sel-menu';
    node.setAttribute('role', 'listbox');
    node.innerHTML = Array.prototype.map.call(native.options, (o, i) =>
      '<button type="button" role="option" data-i="' + i + '"' +
        ' aria-selected="' + (i === native.selectedIndex) + '">' +
        '<span class="mi-t">' + esc(o.textContent) + '</span>' +
        '<span class="mi-c">' + (i === native.selectedIndex ? icon('check', 'ico-sm') : '') + '</span>' +
      '</button>'
    ).join('');

    document.body.appendChild(node);
    selMenu = node;
    selAnchor = btn;

    const r = btn.getBoundingClientRect();
    node.style.minWidth = Math.round(r.width) + 'px';
    node.style.left = Math.round(r.left) + 'px';
    node.style.top = Math.round(r.bottom + 6) + 'px';

    const box = node.getBoundingClientRect();
    if (box.bottom > window.innerHeight - 10) {
      node.style.top = Math.max(10, r.top - box.height - 6) + 'px';
      node.classList.add('up');
    }
    if (box.right > window.innerWidth - 10) {
      node.style.left = Math.max(10, window.innerWidth - box.width - 10) + 'px';
    }

    btn.setAttribute('aria-expanded', 'true');
    const on = node.querySelector('[aria-selected="true"]') || node.firstElementChild;
    if (on) on.focus({ preventScroll: true });

    node.addEventListener('click', (e) => {
      const hit = e.target.closest('[data-i]');
      if (!hit) return;
      const index = Number(hit.dataset.i);
      closeSel();
      if (native.selectedIndex === index) return;
      native.selectedIndex = index;
      syncSel(native);
      native.dispatchEvent(new Event('change', { bubbles: true }));
    });

    setTimeout(() => {
      document.addEventListener('click', onSelOutside, true);
      document.addEventListener('keydown', onSelKey, true);
      window.addEventListener('scroll', onSelScroll, true);
      window.addEventListener('resize', closeSel, true);
    }, 0);
  }

  function syncSel(native) {
    const wrap = native.closest('.sel');
    if (!wrap) return;
    const val = wrap.querySelector('.sel-val');
    const opt = native.options[native.selectedIndex];
    if (val && opt) val.textContent = opt.textContent;
  }

  function sel(id, options, value, cls) {
    const cur = options.filter((o) => String(o[0]) === String(value))[0] || options[0];
    return (
      '<div class="sel' + (cls ? ' ' + cls : '') + '">' +
        '<select id="' + id + '" tabindex="-1" aria-hidden="true">' +
          options.map((o) =>
            '<option value="' + esc(o[0]) + '"' +
            (String(o[0]) === String(value) ? ' selected' : '') + '>' + esc(o[1]) + '</option>'
          ).join('') +
        '</select>' +
        '<button class="sel-btn" type="button" data-sel aria-haspopup="listbox" aria-expanded="false">' +
          '<span class="sel-val">' + esc(cur ? cur[1] : '') + '</span>' +
          icon('chevron', 'ico-sm') +
        '</button>' +
      '</div>'
    );
  }

  document.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-sel]');
    if (btn) { e.preventDefault(); openSel(btn); }
  });

  function field(id, label, value, opts) {
    opts = opts || {};
    let control;
    if (opts.options) {
      control = sel(id, opts.options, value);
    } else {
      control =
        '<input class="input" id="' + id + '" type="' + (opts.type || 'text') + '"' +
        ' value="' + esc(value == null ? '' : value) + '"' +
        (opts.placeholder ? ' placeholder="' + esc(opts.placeholder) + '"' : '') +
        (opts.autocomplete ? ' autocomplete="' + opts.autocomplete + '"' : '') +
        (opts.inputmode ? ' inputmode="' + opts.inputmode + '"' : '') + '>';
    }
    return '<div class="field"><label for="' + id + '">' + esc(label) + '</label>' + control + '</div>';
  }

  function copyText(text, button) {
    const done = () => {
      if (!button || button.querySelector('svg')) return;
      const was = button.textContent;
      button.textContent = I18N.t('Copied');
      setTimeout(() => { button.textContent = was; }, 1400);
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done).catch(() => {});
      return;
    }
    const area = document.createElement('textarea');
    area.value = text;
    area.style.position = 'fixed';
    area.style.top = '-1000px';
    document.body.appendChild(area);
    area.select();
    try { document.execCommand('copy'); done(); } catch (err) {}
    document.body.removeChild(area);
  }

  function moveSeg() {
    document.querySelectorAll('.seg').forEach((seg) => {
      const thumb = seg.querySelector('.seg-thumb');
      if (!thumb) return;
      const on = seg.querySelector('button[aria-pressed="true"]');
      if (!on) {
        thumb.classList.remove('on');
        return;
      }
      const s = seg.getBoundingClientRect();
      const b = on.getBoundingClientRect();
      thumb.style.width = b.width + 'px';
      thumb.style.transform = 'translateX(' + (b.left - s.left - 3) + 'px)';
      thumb.classList.add('on');
    });
  }

  return {
    icon, esc, reduced, toast, modal, confirm,
    field, sel, syncSel, copyText, moveSeg,
  };
})();

window.UI = UI;
