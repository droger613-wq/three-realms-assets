// Serves the game from the files kept on this device, so it opens without a
// network. `offline.js` decides which build that is and fetches new ones; files
// are kept by the fingerprint of their content, so builds share what is equal.
const STORE = 'three-realms-files', SCOPE = self.registration.scope;
const at = name => `${SCOPE}stored/${name}`;
let list;
const current = () => list ??= caches.open(STORE).then(c => c.match(at('list')))
  .then(r => r ? r.json() : null).catch(() => null);
const print = async data => [...new Uint8Array(await crypto.subtle.digest('SHA-256', data))]
  .map(b => b.toString(16).padStart(2, '0')).join('').slice(0, 16);

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', e => e.waitUntil((async () => {
  // Older versions kept everything once more for each build.
  for (const name of await caches.keys())
    if (name.startsWith('three-realms-trial-')) await caches.delete(name);
  await self.clients.claim();
})()));
// Another build is in use now.
self.addEventListener('message', () => { list = undefined; });

const serve = async (e, path) => {
  const hash = (await current())?.files[path]?.[0];
  if (!hash) return fetch(e.request);
  const store = await caches.open(STORE), hit = await store.match(at(hash));
  if (hit) return hit;
  // Something this player has not seen before. The browser may still have an
  // older one, and the site a newer one: only the right one is kept.
  let res = await fetch(e.request);
  for (const again of [true, false]) {
    if (!res.ok) return res;
    if (await print(await res.clone().arrayBuffer()) === hash) {
      e.waitUntil(store.put(at(hash), res.clone()).catch(() => {}));
      return res;
    }
    if (again) res = await fetch(e.request.url, { cache: 'reload' });
  }
  return res;
};
self.addEventListener('fetch', e => {
  const { method, url, mode, headers } = e.request;
  if (method !== 'GET' || !url.startsWith(SCOPE) || headers.has('x-direct')) return;
  const path = decodeURIComponent(url.split(/[?#]/)[0].slice(SCOPE.length)) || 'index.html';
  if (['version.json', 'files.json', 'sw.js'].includes(path)) return;
  if (mode === 'navigate') list = undefined;
  e.respondWith(serve(e, path));
});
