/* ---- words that are a little too long ----
   In another language, another theme or with larger letters a word may be wider than its button. Then its letters get smaller, step by step, down to three quarters, and nothing else moves.
   What is cut off with dots is meant to be, and the tabs of the phone look after themselves. This works for whatever is put into the page, before anybody sees it. */
const SNUG_LEAST = .76;
const snugWords = b => {
  const l = [], w = document.createTreeWalker(b, NodeFilter.SHOW_TEXT);
  while (w.nextNode()) if (w.currentNode.data.trim()) l.push(w.currentNode);
  return l;
};
const snugOver = (b, x) => {
  const air = getComputedStyle(b).backgroundColor === 'rgba(0, 0, 0, 0)' ? -1 : 3;      // letters may go up to the edge of a button that nobody sees
  const r = document.createRange(); r.selectNodeContents(x);
  const o = b.getBoundingClientRect(), i = r.getBoundingClientRect();
  return i.width > 0 && (i.left < o.left + air || i.right > o.right - air);
};
/* The bar, the keys at the bottom and those for typing are made for their few short words. */
const SNUG_NOT = '#tabs[role=tablist], #bar, #deck, #type';
function snugOne(b) {
  if (!b.offsetWidth || b.closest(SNUG_NOT)) return;
  const of = new Map();
  for (const x of snugWords(b)) of.set(x.parentElement, [...(of.get(x.parentElement) || []), x]);
  for (const [e, l] of of) {
    const over = () => l.some(x => snugOver(b, x)); if (!over() || getComputedStyle(e).textOverflow === 'ellipsis') continue;
    const was = parseFloat(getComputedStyle(e).fontSize);
    for (let k = .95; k >= SNUG_LEAST && over(); k -= .05) e.style.fontSize = `${(was * k).toFixed(2)}px`;
    e.dataset.snug = 1; if (over()) e.style.cssText += ';overflow-wrap:anywhere;word-break:normal';      // too long even so: then it is cut
  }
}
const snugLoose = l => l.forEach(e => { if (e.dataset.snug) { e.style.fontSize = e.style.overflowWrap = e.style.wordBreak = ''; delete e.dataset.snug; } });
/* Everything once more: other letters, another size, another theme. */
function snug() { snugLoose(document.querySelectorAll('[data-snug]')); document.querySelectorAll('button').forEach(snugOne); }
new MutationObserver(l => {
  const all = new Set();
  for (const { target: e } of l) {
    const b = e.nodeType === 1 && e.closest('button');
    if (b) { snugLoose(b.querySelectorAll('[data-snug]')); snugLoose([b]); all.add(b); } else if (e.nodeType === 1) e.querySelectorAll('button').forEach(x => all.add(x));
  }
  all.forEach(snugOne);
}).observe(document.documentElement, { childList: true, subtree: true });
/* What was out of sight had no size. #app and #pc say by their classes what can be seen. */
let snugDue = 0;
const snugSoon = () => { snugDue = snugDue || requestAnimationFrame(() => { snugDue = 0; document.querySelectorAll('button:not([data-snug])').forEach(snugOne); }); };
let snugWas = '';
new MutationObserver(l => {
  const e = l[0].target, is = [...e.classList].filter(c => /^(v-|tab-|sheet|whom|typing|adds|on$)/.test(c)).join(); if (is !== snugWas) { snugWas = is; snugSoon(); }
}).observe(document.getElementById('app') || document.getElementById('pc') || document.body, { attributes: true, attributeFilter: ['class'] });
document.fonts.addEventListener('loadingdone', snug); addEventListener('resize', snug);
