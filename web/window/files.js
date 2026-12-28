/* ---- files: what has come and what goes, in one list, the newest first ----
   It is only a look back: nothing is written down anywhere, and nothing can be deleted from here. */
const files = (() => {
  const GOES = ['come', 'wait', 'go'];
  const clock = ms => new Date(ms).toLocaleTimeString(LANG, { hour: '2-digit', minute: '2-digit' });
  const name = x => x.n > 1 ? t('more', x.name, x.n - 1) : x.name;
  function came(x) {
    return `<button class="dev in" data-in="${esc(x.id)}"><i class="dk">${icon('in', 21)}</i><span class="dn"><b>${esc(name(x))}</b><span>${esc(t('fCame', nameOf(x.from)))}, ${esc(clock(x.at))}</span></span></button>`;
  }
  function goes(x) {
    const live = GOES.includes(x.s), bad = !live && x.s !== 'there', k = x.s !== 'wait' ? x.s : !x.on ? x.pc ? 'pc' : 'later' : x.pc ? 'next' : 'wait', what = t('s-' + k, x.to || t('phone'), pct(Math.floor(x.p * 100)));
    const button = live ? `<button class="lk" data-no="${esc(x.id)}">${esc(t('cancel'))}</button>` : bad ? `<button class="lk" data-again="${esc(x.id)}">${esc(t('again'))}</button>` : '';
    const time = live ? '' : ', ' + clock(x.at);      // how far it is says enough while it goes
    return `<div class="dev${x.s === 'go' ? ' goes' : ''}${bad ? ' bad' : ''}" style="--p:${x.s === 'go' ? x.p : 0}"><i class="dk">${icon('to', 21)}</i><div class="dn"><b>${esc(name(x))}</b><span>${esc(what + time)}</span></div>${button}</div>`;
  }
  function render() {
    if (!st) return;
    const l = [...(st.came || []).map(x => ({ ...x, in: true })), ...(st.sends || [])].sort((a, b) => b.at - a.at);
    fill($('files'), l.map(x => x.in ? came(x) : goes(x)).join('') || `<p class="none">${esc(t('filesNone'))}</p>`);
  }
  $('files').onclick = e => {
    const { in: came_, no, again } = (e.target.closest('[data-in], [data-no], [data-again]') || { dataset: {} }).dataset;
    if (came_) tell({ t: 'show', id: came_ });
    if (no) tell({ t: 'unsend', id: no });
    if (again) tell({ t: 'again', id: again });
  };
  $('inbox').onclick = () => tell({ t: 'inbox' });
  return { render };
})();
