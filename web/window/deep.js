/* ---- what takes the whole window for a while: the languages, the themes, the password of this PC ----
   One of them is open at a time. The arrow, Esc and a choice lead back to where somebody was, and the focus returns to the button that has opened it. */
const deep = (() => {
  const TITLE = { langs: 'lang', skins: 'skin', pass: 'pass', shared: 'shared' };
  let is = '', from = null;
  function open(k, first) {
    from = document.activeElement;
    is = k;
    draw();
    const e = first && first();
    (e || $('deeph')).focus({ preventScroll: true });
  }
  function close() {
    if (!is) return false;
    is = '';
    draw();
    // The button may have been drawn anew meanwhile.
    const e = from && (from.isConnected ? from : from.id && $(from.id) || $$(`[data-w="${from.dataset.w}"]`)[0]);
    if (e) e.focus({ preventScroll: true });
    return true;
  }
  function draw() {
    $('deep').hidden = !is;
    $('deep').dataset.is = is;
    $('top').inert = $('land').inert = !!is;
    $('deeph').textContent = is ? t(TITLE[is]) : '';
  }
  $('deepx').onclick = close;
  return { open, close, draw, get is() { return is; } };
})();

/* ---- the folders that a phone may look into. The four that everybody has stand there from the start, all of them off. Others can be added and taken off again ---- */
const shares = (() => {
  const row = s => `<div class="r">${icon('folder', 21)}<span id="sh-${esc(s.id)}"><b>${esc(s.name || t(s.id))}</b>${s.path ? `<small>${esc(s.path)}</small>` : ''}</span>${s.path ? `<button class="lk" data-off="${esc(s.id)}" aria-describedby="sh-${esc(s.id)}">${esc(t('unshare'))}</button>` : ''}<button class="sw${s.on ? ' on' : ''}" role="switch" data-share="${esc(s.id)}" aria-labelledby="sh-${esc(s.id)}" aria-checked="${s.on}">${cookie('ck', 28)}</button></div>`;
  function render() {
    if (!st) return;
    // A switch that is pressed keeps the focus, and slides over instead of being another one.
    const is = st.shares.map(s => s.id + (s.name || '')).join() + LANG;
    if ($('shares').dataset.is !== is) $('shares').innerHTML = st.shares.map(row).join('');
    $('shares').dataset.is = is;
    $$('[data-share]', $('shares')).forEach((e, i) => flip(e, st.shares[i].on));
  }
  $('shareb').onclick = () => { render(); deep.open('shared'); };
  $('shadd').onclick = () => tell({ t: 'share', do: 'add' });
  $('shares').onclick = e => {
    const { share, off } = (e.target.closest('[data-share], [data-off]') || { dataset: {} }).dataset;
    if (off) tell({ t: 'share', do: 'remove', id: off });
    if (share) tell({ t: 'share', id: share, v: !st.shares.find(s => s.id === share).on });
  };
  return { render };
})();

/* A word about what was just done. */
let saidTimer = 0;
function note(words) {
  $('said').textContent = words;
  $('said').hidden = !words;
  clearTimeout(saidTimer);
  saidTimer = setTimeout(() => { $('said').hidden = true; }, 2600);
}

/* ---- the password of this PC. The page only has it while somebody looks at it ---- */
const pass = (() => {
  let waits = null;
  const ask = o => new Promise(ok => { waits = ok; tell({ t: 'password', ...o }); });
  const heard = v => { const f = waits; waits = null; if (f) f(v); };
  function say(k) {
    $('passw').textContent = t(k);
    $('passw').className = k === 'short' || k === 'weak' ? 'bad' : '';
  }
  async function open() {
    deep.open('pass');
    say('passRule');
    $('passi').value = '';
    $('passi').value = (await ask({ do: 'show' })).v;
  }
  $('passon').onclick = () => tell({ t: 'password', do: 'off', v: !st.off });
  $('passr').onclick = async () => {
    $('passi').value = (await ask({ do: 'invent' })).new;
    say('passMade');
  };
  $('passi').oninput = () => say('passRule');
  $('passf').onsubmit = async e => {
    e.preventDefault();
    const v = await ask({ v: $('passi').value.normalize('NFC') });
    if (v.no) { say(v.no); $('passi').focus(); return; }
    deep.close();
    note(t('passSaved'));
  };
  $('passb').onclick = open;
  return {
    open, heard,
    show: async () => (await ask({ do: 'show' })).v,
    render() {
      flip($('passon'), !st.off);
      $('passf').hidden = st.off;
      $('passb').firstElementChild.textContent = t(st.off ? 'offW' : 'onW');
    },
  };
})();
