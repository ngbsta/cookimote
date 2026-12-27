/* ---- favourites: up to twelve things on the PC that one tap opens ---- */
let editing = false;
/* Well known places get a drawing of what they are for, the rest their first letter. An emoji of one's own beats both. */
const KINDS = [['note', /spotify|music\.|soundcloud|deezer|tidal\.|radio/], ['tv', /youtu\.?be|twitch|kick\.com|exxen|blutv|gain\.tv|tabii|trtizle|puhutv/], ['film', /netflix|primevideo|disneyplus|hbomax|\bmax\.com|mubi|skyshowtime|plex\.|jellyfin|stremio|imdb|tv\.apple|hulu/], ['game', /^steam:|steampowered|epicgames|gog\.com|xbox|playstation|battle\.net|riotgames/]];
const badge = (f, s = 35) => { const k = !f.icon && KINDS.find(x => x[1].test(f.url.toLowerCase())); return k ? icon(k[0], s) : `<b>${esc(f.icon || [...f.name][0].toLocaleUpperCase(LANG))}</b>`; };
function favHtml() {
  const l = info.favs || [];
  return `<div class="hd"><h2>${esc(t('favs'))}</h2><span>${l.length && l.length < 12 ? `<button class="fa">${esc(t('add'))}</button>` : ''}${l.length ? `<button class="fe">${esc(t(editing ? 'editDone' : 'edit'))}</button>` : ''}</span></div><div class="favs">${tiles(!l.length)}</div>`;
}
const tiles = (add, s) => (info.favs || []).map((f, i) => `<button class="fav" data-n="${i}">${badge(f, s)}<span>${esc(f.name)}</span>${editing ? `<i class="pn">${icon('pen', 16)}</i>` : ''}</button>`).join('') + (add ? `<button class="fav add">${icon('plus', s || 28)}<span>${esc(t('add'))}</span></button>` : '');
function bindFavs(b, short) {
  $$('.fav', b).forEach(e => { e.onclick = () => { buzz(); if (e.classList.contains('add')) editFav(-1); else if (editing) editFav(+e.dataset.n); else { ask({ t: 'open', i: +e.dataset.n }); if (short) closeSheet(); } }; });
  const a = b.querySelector('.fa'); if (a) a.onclick = () => { buzz(); editFav(-1); };
  const f = b.querySelector('.fe'); if (f) f.onclick = () => { buzz(); editing = !editing; if (LAY) return showFavs(); b.querySelector('.fv').innerHTML = favHtml(); bindFavs(b, short); };
}
const showFavs = () => { if (LAY) return LAY.favs(); const f = $('more').querySelector('.fv'); if (f) { f.innerHTML = favHtml(); bindFavs($('more')); } else drawMore(); };
after('favs', showFavs);

function editFav(i) {
  const l = [...(info.favs || [])], f = i < 0 ? { name: '', url: '', icon: '' } : l[i], put = v => { info.favs = v; ask({ t: 'favs', l: v }); on.favs(); chosen(); };
  sheet(() => `<h2>${esc(t(i < 0 ? 'favNew' : 'favEdit'))}</h2><div class="fld2"><label class="fld"><span>${esc(t('fName'))}</span><input id="f1" maxlength="24" autocomplete="off"></label><label class="fld"><span>${esc(t('fIcon'))}</span><input id="f3" maxlength="8" autocomplete="off" autocorrect="off"></label></div><label class="fld"><span>${esc(t('fUrl'))}</span><input id="f2" maxlength="500" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" placeholder="${esc(t('fUrlP'))}"></label>
    <div class="acts">${i < 0 ? '' : `<button class="btn bad" id="fd">${esc(t('del'))}</button><button class="btn sq" id="fl" data-a="earlier"${i ? '' : ' disabled'}>${icon('left', 22)}</button><button class="btn sq" id="fr" data-a="later"${i < l.length - 1 ? '' : ' disabled'}>${icon('right', 22)}</button>`}<button class="btn main" id="fs">${esc(t('saveF'))}</button></div>`, () => {
    $('f1').value = f.name; $('f2').value = f.url; $('f3').value = f.icon || '';
    const get = () => ({ name: $('f1').value.trim(), url: $('f2').value.trim(), icon: $('f3').value.trim() });
    $('fs').onclick = () => { const v = get(); const e = !v.name ? 'f1' : !v.url ? 'f2' : ''; if (e) { $(e).focus(); return; } buzz(); if (i < 0) l.push(v); else l[i] = v; put(l); };
    if (i < 0) return;
    $('fd').onclick = () => { buzz(); l.splice(i, 1); if (!l.length) editing = false; put(l); };
    const mv = d => { buzz(); l[i] = get(); [l[i], l[i + d]] = [l[i + d], l[i]]; info.favs = l; ask({ t: 'favs', l }); on.favs(); editFav(i + d); };
    $('fl').onclick = () => mv(-1); $('fr').onclick = () => mv(1);
  }, null, 'fav');
}
