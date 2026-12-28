/* Keeps the few files of this page on the phone, so that it opens without the internet as well: at home it can then still lead to the address of the PC there.
   What it has is shown at once. A new version is fetched behind it and counts from the next time on. */
const KEPT = 'cookimote-door-%BUILD%', FILES = ['./', 'door.js', 'icon-48.png', 'icon-180.png', 'icon-512.png', 'manifest.webmanifest'];
addEventListener('install', e => e.waitUntil(caches.open(KEPT).then(c => c.addAll(FILES.map(f => new Request(f, { cache: 'reload' })))).then(() => skipWaiting())));
addEventListener('activate', e => e.waitUntil(caches.keys().then(l => Promise.all(l.filter(k => k.startsWith('cookimote-door-') && k !== KEPT).map(k => caches.delete(k)))).then(() => clients.claim())));
addEventListener('fetch', e => {
  const u = new URL(e.request.url), here = new URL('./', location);
  // The words of the language that this phone speaks: kept from the first time on.
  if (e.request.method === 'GET' && u.origin === here.origin && /\/lang-[\w-]+\.json$/.test(u.pathname)) return e.respondWith(caches.open(KEPT).then(async c => (await c.match(e.request)) || fetch(e.request).then(r => { if (r.ok) c.put(e.request, r.clone()); return r; })));
  if (e.request.method === 'GET' && u.origin === here.origin && !u.search && FILES.some(f => new URL(f, here).pathname === u.pathname)) e.respondWith(caches.match(e.request.mode === 'navigate' ? './' : e.request).then(r => r || fetch(e.request)));
});
