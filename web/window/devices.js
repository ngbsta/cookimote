/* ---- the devices ----
   Phones, tablets and PCs in one list: first whoever is connected, then the PCs that are online, then whoever was here last. Some PCs can be connected to, others may only come to this one. So the row of a PC says more:
   which of the two, whether it is online, what is going on between the two, and why it did not work. */
const devices = (() => {
  const EVERY = 60000;                  // a PC is asked at most once in this time whether it is there
  let menu = '', naming = '';           // whose menu is open, and whose name is being typed
  const online = {}, last = {};         // whether a PC is there, and when it was asked
  const fails = {};                     // why a connection did not come about: { why, who }
  let keys = null, fresh = '';          // what is needed to ask them; and who has just come onto the list

  /* ---- whether they are there: only while somebody looks ---- */
  async function ask() {
    if (!st || document.hidden || tab !== 'devs') return;
    const pcs = st.devices.filter(d => d.to && !(st.desk[d.id] || {}).on && performance.now() - (last[d.id] ?? -EVERY) >= EVERY);
    if (!pcs.length) return;
    pcs.forEach(d => { last[d.id] = performance.now(); });
    const have = await keysOf(pcs.map(d => d.id));
    for (const d of pcs) {
      const p = have[d.id];
      const when = last[d.id];
      // Whatever was heard of it meanwhile is newer than this answer.
      if (p) look(p, () => mates.keep(p)).then(v => { if (last[d.id] === when) said(d.id, v); });
    }
  }
  /* The keys come from the program once, and again when there is a PC that is not among them. */
  async function keysOf(ids) {
    if (!keys || ids.some(id => !keys[id])) {
      const l = (await program.ask({ t: 'pcs' })).l;
      keys = Object.fromEntries(await Promise.all(l.filter(Boolean).map(async m => [m.id, await mates.read(m)])));
    }
    return keys;
  }
  function said(id, v) {
    if (v === 'gone') return tell({ t: 'lost', id });
    if (v === 'here') { last[id] = performance.now(); tell({ t: 'online', id }); }
    online[id] = v === 'here' ? true : v === 'away' ? false : undefined;
    render();
  }
  setInterval(ask, 3000);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) ask(); });

  /* ---- what a row says ---- */
  const deskOf = d => (st.desk || {})[d.id] || {};
  function busy(d) {
    const f = fails[d.id];
    return f && (f.why === 'busy' && f.who || f.why === 'managing') ? f : null;
  }
  const WHY = { away: 'fAway', net: 'fNet', hub: 'fHub', busy: 'many', direct: 'fDirect', oldPc: 'oldPc', oldPhone: 'newPc', here: 'fHere', same: 'fSame', lost: 'fAway' };
  function saysPc(d) {
    const on = deskOf(d).on, f = fails[d.id];
    if (on === 'by') return t('dBy');
    if (on === 'of') return listed(t('dOf'), deskOf(d).ms && t('delay', deskOf(d).ms));
    if (busy(d)) return f.why === 'busy' ? t('dBusy', f.who) : t('dManaging');
    return d.by && !d.to ? t('dMay') : listed(seen(d), d.by && t('dMayToo'));
  }
  /* Whether it is there, as far as somebody has asked. */
  const seen = d => online[d.id] ? t('dOnline') : t(online[d.id] === false ? 'dOff' : 'lastOn', ago(d.seen));
  function says(d) {
    if (d.pc) return saysPc(d);
    const p = st.phones.find(x => x.id === d.id);
    return p || d.on ? listed(t('on'), p && p.ms && t('ms', p.ms), p && p.live && t('looks')) : t('dOff', ago(d.seen));
  }
  function reason(d) {
    const f = fails[d.id];
    return f && !busy(d) && !deskOf(d).on ? t(WHY[f.why] || 'fAway', f.who || d.name) : '';
  }
  function buttons(d) {
    if (!d.pc) return '';
    const on = deskOf(d).on, b = (what, k, kind = '') => `<button class="lk${kind}" data-do="${what}">${esc(t(k))}</button>`;
    if (on === 'by') return b('cut', 'cut');
    if (on === 'of') return b('front', 'session', ' main');
    if (on === 'calls') return b('stop', 'calls', ' main');
    if (busy(d)) return sure.is('take' + d.id) ? b('take', 'takeSure', ' sure') : b('take', 'take');
    if (!d.to) return '';
    return b('connect', 'connect', online[d.id] ? ' main' : '');
  }
  function menuOf(d) {
    if (menu !== d.id) return '';
    const on = d.on || deskOf(d).on === 'of', bin = sure.is('remove' + d.id);
    const row = (what, i, k, kind = '') => `<button${kind} role="menuitem" data-do="${what}">${icon(i, 18)}${esc(t(k))}</button>`;
    return `<div class="pop" role="menu">${on ? row('cut', 'x', 'cut') : ''}${row('rename', 'pen', 'rename')}${row('remove', 'bin', bin ? 'removeSure' : 'remove', bin ? ' class="sure"' : '')}</div>`;
  }
  function row(d) {
    const on = d.on || deskOf(d).on === 'of', name = naming === d.id ? `<input maxlength="30" spellcheck="false" aria-label="${esc(t('rename'))}">` : `<b>${esc(nameOf(d.name))}</b>`, why = reason(d);
    return `<div class="dev${on ? ' on' : ''}${fresh === d.id ? ' new' : ''}${why ? ' why' : ''}" data-d="${esc(d.id)}"><i class="dk">${icon(d.pc ? 'pc' : d.tablet ? 'tablet' : 'phone', 22)}</i>
      <div class="dn">${name}<span>${esc(says(d))}</span>${why ? `<span class="no">${esc(why)}</span>` : ''}</div>${buttons(d)}
      <button class="lk sq" data-do="menu" aria-haspopup="menu" aria-expanded="${menu === d.id}" aria-label="${esc(t('other', nameOf(d.name)))}">${icon('dots', 20)}</button>${menuOf(d)}</div>`;
  }
  const rank = d => d.on || deskOf(d).on ? 0 : d.pc && online[d.id] ? 1 : 2;
  const sorted = () => [...st.devices].sort((a, b) => rank(a) - rank(b) || b.seen - a.seen);

  /* ---- and what its buttons do ---- */
  const DO = {
    menu(d) { menu = menu === d.id ? '' : d.id; sure.calm(); render(); focus(d.id, menu ? '.pop button' : '[data-do=menu]'); },
    connect(d, take) { delete fails[d.id]; tell({ t: 'connect', id: d.id, take: !!take }); render(); },
    take(d) { sure.ask('take' + d.id, () => DO.connect(d, true)); },
    front: d => tell({ t: 'front', id: d.id }),
    stop: d => tell({ t: 'stop', id: d.id }),
    cut(d) { menu = ''; tell({ t: deskOf(d).on === 'of' ? 'stop' : 'cut', id: d.id }); render(); },
    rename(d) { menu = ''; naming = d.id; render(true); type(d); },
    remove(d) { sure.ask('remove' + d.id, () => { menu = ''; tell({ t: 'remove', id: d.id }); }); },
    forget() { sure.ask('forget', () => tell({ t: 'forget' })); },
  };
  function focus(id, what) {
    const e = $$(`.dev[data-d="${CSS.escape(id)}"] ${what}`, $('devs'))[0];
    if (e) e.focus({ preventScroll: true });
  }
  /* The name turns into a field where it stands. Enter or a click elsewhere keep what was typed, Esc does not. */
  function type(d) {
    const f = $$('.dev input', $('devs'))[0];
    let over = false;
    function end(keep) {
      if (over) return;
      over = true;
      const v = f.value.trim();
      naming = '';
      if (keep && v && v !== d.name) { d.name = v; tell({ t: 'rename', id: d.id, v }); }
      render();
    }
    f.value = d.name;
    f.focus();
    f.select();
    f.onblur = () => end(true);
    f.onkeydown = e => {
      const yes = e.key === 'Enter' && !e.isComposing;
      if (!yes && e.key !== 'Escape') return;
      e.preventDefault();
      e.stopPropagation();
      end(yes);
      focus(d.id, '[data-do=menu]');
    };
  }
  $('devs').onclick = e => {
    const b = e.target.closest('[data-do]'), at = e.target.closest('.dev');
    if (b) DO[b.dataset.do](at && st.devices.find(d => d.id === at.dataset.d));
  };
  addEventListener('pointerdown', e => { if (menu && !e.target.closest('.pop, [data-do=menu]')) { menu = ''; render(); } });
  $('devs').addEventListener('keydown', e => {
    const n = { ArrowDown: 1, ArrowUp: -1 }[e.key], all = $$('.pop button', $('devs')), i = all.indexOf(document.activeElement);
    if (n && i >= 0) { e.preventDefault(); (all[i + n] || all[i]).focus(); }
  });

  /* While a name is being typed, nothing may take the field away. */
  function render(anew) {
    if (!st || naming && anew !== true) return;
    const box = $('devs'), l = sorted(), at = document.activeElement && document.activeElement.closest('#devs .dev'), which = at && [at.dataset.d, document.activeElement.dataset.do];
    if (menu && !l.some(d => d.id === menu)) menu = '';
    const all = l.length > 1 ? `<button class="lk all${sure.is('forget') ? ' sure' : ''}" data-do="forget">${esc(t(sure.is('forget') ? 'forgetSure' : 'forgetB'))}</button>` : '';
    const late = st.late && (sure.of.startsWith('remove') || sure.is('forget')) ? `<p class="late" role="status">${esc(t('late'))}</p>` : '';
    const open = st.number && !st.off && sure.of.startsWith('remove') ? `<p class="late" role="status">${esc(t('knows'))}</p>` : '';
    fill(box, late + open + (l.map(row).join('') || `<p class="none">${esc(t('devNone'))}</p>`) + all);
    if (which && !box.contains(document.activeElement) && which[1]) focus(which[0], `[data-do=${which[1]}]`);
    turn();
    ask();
  }
  /* A menu opens upwards where there is no room below. */
  function turn() {
    const p = $$('.pop', $('devs'))[0];
    if (!p) return;
    p.classList.remove('up');
    const r = p.getBoundingClientRect(), box = $('devs').getBoundingClientRect();
    p.classList.toggle('up', r.bottom > box.bottom - 4 && r.top - box.top > r.height + 40);
  }
  setInterval(() => { if (!document.hidden && tab === 'devs') render(); }, 20000);
  return {
    render, said, seen,
    failed(v) { fails[v.id] = v; if (v.why === 'away') online[v.id] = false; render(); },
    closeMenu() { if (!menu) return false; const id = menu; menu = ''; render(); focus(id, '[data-do=menu]'); return true; },
  };
})();
