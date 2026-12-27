/* ---- settings, and what has happened ---- */
const settings = (() => {
  const BAD = /wrong|failed|^late|full|no-name|no-webview|gdi|fault|far-(none|strict|unsafe)/;
  const FILES = /^(file$|send-|clip-)/;      // these stand in the list of files

  $('langs').innerHTML = `<div>${Object.entries(LANGS).map(([k, l]) => `<button role="option" lang="${k}" data-l="${k}"><span>${esc(l.name)}</span>${icon('check', 22)}</button>`).join('')}</div>`;
  { const n = Object.keys(LANGS).length, e = $('langs').firstElementChild; e.style.setProperty('--n3', Math.ceil(n / 3)); e.style.setProperty('--n2', Math.ceil(n / 2)); }
  $('langs').onclick = e => {
    const b = e.target.closest('[data-l]');
    if (b) { tell({ t: 'lang', v: b.dataset.l }); deep.close(); }
  };
  const chosen = (e, a) => () => $$(`[aria-${a}=true]`, e)[0];
  $('lang').onclick = () => deep.open('langs', chosen($('langs'), 'selected'));
  $('worn').onclick = () => deep.open('skins', chosen($('skins'), 'checked'));
  /* They stand in columns, from top to bottom. */
  $('langs').addEventListener('keydown', e => {
    const all = $$('button', $('langs')), i = all.indexOf(document.activeElement), high = all.filter(b => b.offsetLeft === all[0].offsetLeft).length;
    const n = { ArrowDown: 1, ArrowUp: -1, ArrowRight: high, ArrowLeft: -high }[e.key];
    if (n && i >= 0) { e.preventDefault(); (all[i + n] || all[i]).focus(); }
  });
  /* The page stays where it is: what somebody has chosen is worn at once, all around it. */
  const looks = $('skins').lastElementChild;
  looks.innerHTML = THEMES.map(k => `<button class="look" role="radio" data-look="${k.id}"><span><b></b>${icon('check', 22)}</span><img alt="" src="/theme/${k.id}/preview.webp?v=%BUILD%"></button>`).join('');
  lookPick(looks, v => tell({ t: 'skin', v }));
  arrows(looks, 4);
  $('auto').onclick = () => tell({ t: 'auto', v: !st.auto });
  $('menu').onclick = () => tell({ t: 'row', v: !st.row });

  function entry(e) {
    const what = t('e:' + e.id, ...e.a.map(e.id === 'timer-on' ? a => duration(+a) : nameOf));
    return `<div${BAD.test(e.id) ? ' class="bad"' : ''}><time>${new Date(e.t).toTimeString().slice(0, 5)}</time><span>${esc(what)}${e.n > 1 ? ' ×' + e.n : ''}</span></div>`;
  }
  function render() {
    if (!st) return;
    $$('button', looks).forEach(b => { b.setAttribute('aria-checked', b.dataset.look === NEXT); b.querySelector('b').textContent = themeName(b.dataset.look); });
    $('lang').firstElementChild.textContent = LANGS[LANG].name;
    $('worn').firstElementChild.textContent = themeName(NEXT);
    $$('button', $('langs')).forEach(b => b.setAttribute('aria-selected', b.dataset.l === LANG));
    pass.render();
    deep.draw();
    flip($('auto'), st.auto);
    flip($('menu'), st.row);
    $('menu').parentElement.title = t('tip-' + st.tip);
    fill($('log'), st.log.filter(e => !FILES.test(e.id)).map(entry).join(''));
    $('ver').textContent = t('ver', '%VER%', '%NUMBER%');
  }
  return { render };
})();
