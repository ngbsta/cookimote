/* ---- the bar above the picture ----
   What the other PC is called, how fast it answers, which of its monitors is shown, and what else can be chosen. On the whole screen it comes when the mouse touches the upper edge. */
const bar = (() => {
  const far = $('far'), lag = $('lag');
  const QUALITIES = ['q0', 'q1', 'q2'];
  let full = false, told = false, gone = 0;      // whether it covers the whole screen, whether somebody has been told how to get back, and until when that stands there
  const open = () => !$('menu').hidden;

  function render() {
    const mons = info.mons, many = live && mons.length > 1;
    $('mons').hidden = !many;
    fill($('mons'), many ? mons.map((m, i) => `<button data-n="${i}" aria-pressed="${i === stage.number()}" aria-label="${esc(t('mon', i + 1))}" title="${esc(t('mon', i + 1))}">${i + 1}</button>`).join('') : '');
    fill($('quality'), QUALITIES.map((k, i) => `<button role="radio" data-n="${i}" aria-checked="${i === stage.quality}">${esc(t(k))}</button>`).join(''));
    for (const [id, k] of [['whole', full ? 'fullX' : 'full'], ['small', 'small'], ['bye', 'close']]) {
      $(id).title = t(k);
      $(id).setAttribute('aria-label', t(k));
    }
    flip($('hear'), sound.wanted && !sound.barred);
    $('hear').disabled = sound.barred;
    $('mute').hidden = !sound.barred;
    $('optb').setAttribute('aria-expanded', open());
    if (!live) lag.textContent = '';
  }
  const keep = v => program.tell({ t: 'look', v });

  $('mons').onclick = e => {
    const b = e.target.closest('button');
    if (!b) return;
    stage.show(+b.dataset.n);
    keep({ mon: +b.dataset.n });
    render();
    keys.focus();
  };
  $('quality').onclick = e => {
    const b = e.target.closest('button');
    if (!b) return;
    stage.finer(+b.dataset.n);
    keep({ q: +b.dataset.n });
    render();
    $$('[aria-checked=true]', $('quality'))[0].focus();
  };

  $('hear').onclick = () => {
    sound.play(!sound.wanted);
    keep({ sound: sound.wanted });
    render();
  };

  /* ---- what is behind "Options" ---- */
  function options(v, focus) {
    $('menu').hidden = !v;
    render();
    if (!focus) return;
    if (v) $$('[aria-checked=true]', $('quality'))[0].focus(); else $('optb').focus();
  }
  $('optb').onclick = e => { const v = !open(); options(v, v && !e.detail); if (!v) keys.focus(); };
  addEventListener('pointerdown', e => { if (open() && !e.target.closest('#more')) options(false); }, true);
  /* These would only do something on this PC if somebody pressed them. */
  const there = (...codes) => () => { options(false); keys.focus(); if (says.open()) keys.chord(...codes); };
  $('alttab').onclick = there('AltLeft', 'Tab');
  $('winkey').onclick = there('MetaLeft');

  /* ---- the window ---- */
  $('small').onclick = () => program.tell({ t: 'small' });
  $('bye').onclick = () => leave();
  /* A click leaves the keyboard with the other PC. */
  $('bar').addEventListener('pointerdown', e => { if (!e.target.closest('#menu')) e.preventDefault(); });

  /* ---- the whole screen. Then all keys come here, also those that Windows would take, if the browser can do that ---- */
  $('whole').onclick = () => { if (full) back(); else enter(); keys.focus(); };
  async function enter() {
    try { await document.documentElement.requestFullscreen({ navigationUI: 'hide' }); } catch (e) { return; }
    try { await host.allKeys(); keys.whole(true); } catch (e) {}
  }
  const back = () => document.exitFullscreen().catch(() => {});
  document.addEventListener('fullscreenchange', () => {
    full = !!document.fullscreenElement;
    if (!full) keys.whole(false);
    far.classList.toggle('full', full);
    far.classList.remove('peeks');
    options(false);
    hint(full && !told);
  });
  /* How to get back. Not everybody wants anything to move, so it is not the movement that says when this has been there for long enough. */
  function hint(v) {
    clearTimeout(gone);
    $('tip').hidden = !v;
    if (v) { told = true; gone = setTimeout(hint, 4600, false); }
  }
  function near(e) {
    if (!full) return;
    if (e.clientY < 10) far.classList.add('peeks');
    else if (e.clientY > 70 && !open()) far.classList.remove('peeks');
  }
  addEventListener('pointermove', near);
  addEventListener('pointerdown', near);

  /* ---- with the keyboard: from button to button, and with Esc back to the other PC ---- */
  function key(e) {
    if (e.key !== 'Escape') return;
    e.preventDefault();
    if (open()) options(false, true); else { far.classList.remove('peeks'); keys.focus(); }
  }
  const buttons = () => $$('button', $('bar')).filter(b => b.checkVisibility() && !b.closest('#menu'));
  const inside = () => $$('button', $('menu'));
  $('bar').addEventListener('keydown', e => {
    const n = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key], l = $('menu').contains(document.activeElement) ? inside() : buttons(), i = l.indexOf(document.activeElement);
    if (!n || i < 0) return;
    e.preventDefault();
    (l[i + n] || l[i]).focus();
  });
  return {
    render, key,
    get full() { return full; },
    name(n) { $('name').textContent = document.title = n; },
    delay(v) { lag.textContent = t('ms', v); },
    /* Esc was held: out of the whole screen, or up to the bar. */
    out() {
      if (full) return back();
      keys.free();
      buttons()[0].focus({ focusVisible: true });
    },
    close: () => options(false),
  };
})();
