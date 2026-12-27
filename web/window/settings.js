/* ---- settings, and what has happened ---- */
const settings = (() => {
  const BAD = /wrong|failed|^late|full|no-name|no-webview|gdi|fault|far-(none|strict|unsafe)/;
  const FILES = /^(file$|send-|clip-)/;      // these stand in the list of files
  let open = false;                         // the list of languages takes the place of the tab

  function langs(on) {
    if (on === open) return;
    open = on;
    render();
    if (on) ($$('[aria-selected=true]', $('langs'))[0] || $('langs')).focus({ preventScroll: true }); else if (tab === 'set') $('lang').focus({ preventScroll: true });
  }
  $('langs').innerHTML = `<div>${Object.entries(LANGS).map(([k, l]) => `<button role="option" lang="${k}" data-l="${k}">${esc(l.name)}</button>`).join('')}</div>`;
  $('langs').onclick = e => {
    const b = e.target.closest('[data-l]');
    if (b) { tell({ t: 'lang', v: b.dataset.l }); langs(false); }
  };
  $('lang').onclick = () => langs(true);
  $('langx').onclick = () => langs(false);
  /* They stand in columns, from top to bottom. */
  $('langs').addEventListener('keydown', e => {
    const all = $$('button', $('langs')), i = all.indexOf(document.activeElement), high = all.filter(b => b.offsetLeft === all[0].offsetLeft).length;
    const n = { ArrowDown: 1, ArrowUp: -1, ArrowRight: high, ArrowLeft: -high }[e.key];
    if (n && i >= 0) { e.preventDefault(); (all[i + n] || all[i]).focus(); }
  });

  /* The list of themes opens above its button and closes with a choice, Esc or a click anywhere else. */
  function skins(on) {
    $('skins').hidden = !on;
    $('worn').setAttribute('aria-expanded', on);
    if (!on) return;
    const now = $$('[aria-checked=true]', $('skins'))[0];
    now.scrollIntoView({ block: 'nearest' });
    now.focus();
  }
  $('worn').onclick = () => skins($('skins').hidden);
  addEventListener('pointerdown', e => { if (!$('skins').hidden && !e.target.closest('#skins, #worn')) skins(false); });
  arrows($('skins'), 1);
  $('auto').onclick = () => tell({ t: 'auto', v: !st.auto });
  $('menu').onclick = () => tell({ t: 'row', v: !st.row });

  function flip(b, on) { b.classList.toggle('on', on); b.setAttribute('aria-checked', on); }
  function entry(e) {
    const what = t('e:' + e.id, ...e.a.map(e.id === 'timer-on' ? a => duration(+a) : nameOf));
    return `<div${BAD.test(e.id) ? ' class="bad"' : ''}><time>${new Date(e.t).toTimeString().slice(0, 5)}</time><span>${esc(what)}${e.n > 1 ? ' ×' + e.n : ''}</span></div>`;
  }
  function render() {
    if (!st) return;
    pc.classList.toggle('langs', open && tab === 'set');
    if ($('skins').lang !== LANG) {
      $('skins').lang = LANG;
      $('skins').innerHTML = lookList('');
      lookPick($('skins'), v => { tell({ t: 'skin', v }); skins(false); $('worn').focus(); });
    }
    $('lang').firstElementChild.textContent = LANGS[LANG].name;
    $('worn').firstElementChild.textContent = themeName(NEXT);
    $$('button', $('langs')).forEach(b => b.setAttribute('aria-selected', b.dataset.l === LANG));
    flip($('auto'), st.auto);
    flip($('menu'), st.row);
    $('menu').parentElement.title = t('tip-' + st.tip);
    fill($('log'), st.log.filter(e => !FILES.test(e.id)).map(entry).join(''));
    $('ver').textContent = t('ver', '%VER%', '%NUMBER%');
  }
  return {
    render, langs,
    close() {
      if (!$('skins').hidden) { skins(false); $('worn').focus(); return true; }
      if (open) { langs(false); return true; }
      return false;
    },
  };
})();
