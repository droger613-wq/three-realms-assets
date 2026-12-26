// Offline cache for the trial build: cache-first for same-origin GETs,
// runtime-caching wasm/js/assets on first load so PWA play works offline.
const COMMIT = '__BUILD_COMMIT__';
const CACHE = `three-realms-trial-${COMMIT}`;
self.addEventListener('install', e => {
  e.waitUntil(caches.open(CACHE).then(c =>
    c.addAll(['./', `./index.html?v=${COMMIT}`, `./manifest.webmanifest?v=${COMMIT}`, `./icon.svg?v=${COMMIT}`, `./pkg/game_client.js?v=${COMMIT}`, `./pkg/game_client_bg.wasm?v=${COMMIT}`])));
  self.skipWaiting();
});
self.addEventListener('activate', e => {
  e.waitUntil(caches.keys().then(keys => Promise.all(
    keys.filter(k => k !== CACHE).map(k => caches.delete(k)))));
  self.clients.claim();
});
self.addEventListener('fetch', e => {
  if (e.request.method !== 'GET') return;
  const code = /\.(html|js|wasm)$/.test(new URL(e.request.url).pathname)
    || e.request.mode === 'navigate';
  const store = res => { if (!res.ok) return res; const copy = res.clone();
    caches.open(CACHE).then(c => c.put(e.request, copy)); return res; };
  e.respondWith(code
    ? fetch(e.request).then(store).catch(() => caches.match(e.request))
    // Only this build's cache, and past the browser's own cache: an asset from
    // an older build must never be mixed with new code.
    : caches.open(CACHE).then(c => c.match(e.request)).then(hit => hit
      || fetch(new Request(e.request, { cache: 'no-cache' })).then(store)));
});
