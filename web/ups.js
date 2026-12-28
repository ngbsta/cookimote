/* ---- photos and files, one after the other ---- */
let ups = [], busy = null;
const pick = photo => host.pick(photo).then(addFiles);
function addFiles(l) { ups = ups.filter(u => u.s !== 'ok').concat(l.map(f => ({ f, n: f.name || 'photo.jpg', s: 'wait', p: 0 }))); drawUps(); nextUp(); }
function nextUp() {
  if (busy) return;
  const u = busy = ups.find(x => x.s === 'wait'); if (!u) return;
  const end = (s, why) => { u.s = s; u.why = why; busy = null; drawUps(); nextUp(); if (!busy && s === 'ok') buzz(); };
  u.s = 'go';
  way.put(u.f, u.n, p => { u.p = p; const r = document.querySelector(`.up[data-n="${ups.indexOf(u)}"]`); if (r) { r.style.setProperty('--p', p); r.querySelector('small').textContent = pct(Math.floor(p * 100)); } })
    .then(n => { u.n = n; end('ok'); }, e => end('bad', e.why === 'full' ? 'upFull' : 'upBad'));
  drawUps();
}
function drawUps() {
  const e = $('ups'); if (!e) return;
  e.innerHTML = ups.slice(-8).map(u => { const i = ups.indexOf(u); return `<button class="up ${u.s === 'ok' ? 'ok' : u.s === 'bad' ? 'bad' : ''}" data-n="${i}" style="--p:${u.p}"><span>${esc(u.n)}</span><small>${esc(u.s === 'ok' ? t('upOk') : u.s === 'bad' ? t(u.why) : u.s === 'go' ? pct(Math.floor(u.p * 100)) : t('upWait'))}</small><i></i></button>`; }).join('');
  $$('.up.bad', e).forEach(b => { b.onclick = () => { const u = ups[+b.dataset.n]; u.s = 'wait'; u.p = 0; drawUps(); nextUp(); }; });
}
