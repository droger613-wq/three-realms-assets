// Keeps the game on this device (see sw.js for how it is served from there):
// after the first visit what was loaded stays, the player can fetch the rest,
// and a new version is only fetched and used when the player says so.
(() => {
  const BUILD = '__BUILD_COMMIT__', STORE = 'three-realms-files';
  const here = new URL('./', location.href).href, at = name => `${here}stored/${name}`;
  // state: '' not known yet, or one of these with megabytes or percent:
  // part (some files missing), getting, full, new (a new version), updating,
  // ready (the new version is here).
  let state = '', now = null, next = null, busy = false, quiet = 0;
  // The browser remembers only 250 loaded files unless told otherwise.
  performance.setResourceTimingBufferSize?.(3000);
  window.offlineState = () => { quiet = 0; return state; };
  if (!('serviceWorker' in navigator) || !window.caches || !window.crypto?.subtle) {
    for (const f of ['offlineReady', 'offlineAll', 'offlineUpdate', 'offlineRestart', 'offlineRescue']) window[f] = () => {};
    return;
  }
  const worker = navigator.serviceWorker.register('./sw.js', { updateViaCache: 'none' }).catch(() => null);
  const print = async data => [...new Uint8Array(await crypto.subtle.digest('SHA-256', data))]
    .map(b => b.toString(16).padStart(2, '0')).join('').slice(0, 16);
  const direct = (url, cache) => fetch(url, { cache, headers: { 'x-direct': '1' } });
  const json = async (url, cache) => { const r = await direct(url, cache); if (!r.ok) throw r.status; return r.json(); };
  const store = () => caches.open(STORE);
  const stored = async () => new Set((await (await store()).keys()).map(r => r.url));
  const core = path => !path.startsWith('assets/');

  /// Fetches files of `list` that are not here yet. `urls` are addresses the
  /// browser has just loaded them from, so it need not do so again.
  const get = async (list, paths, urls = new Map(), told = () => {}) => {
    const c = await store(), have = await stored();
    const todo = paths.filter(p => !have.has(at(list.files[p][0])));
    const size = p => list.files[p][1], all = todo.reduce((sum, p) => sum + size(p), 0);
    let done = 0, failed = null;
    const one = async path => {
      const hash = list.files[path][0];
      for (const how of ['default', 'reload']) {
        const res = await direct(urls.get(path) ?? `${here}${path}?v=${list.commit}`, how);
        const data = res.ok && await res.arrayBuffer();
        if (!data || await print(data) !== hash) continue;
        const type = res.headers.get('content-type') ?? 'application/octet-stream';
        await c.put(at(hash), new Response(data, { headers: { 'content-type': type } }));
        told((done += size(path)) / all);
        return;
      }
      throw new Error(`cannot fetch ${path}`);
    };
    await Promise.all(Array.from({ length: 6 }, async () => {
      while (todo.length && !failed) await one(todo.shift()).catch(e => { failed = e; });
    }));
    if (failed) throw failed;
  };
  /// From the next start on, the game is this build; what only others need goes.
  const use = async list => {
    const c = await store(), keep = new Set(Object.values(list.files).map(f => at(f[0])));
    await c.put(at('list'), new Response(JSON.stringify(list), { headers: { 'content-type': 'application/json' } }));
    for (const url of await stored()) if (!keep.has(url) && url !== at('list')) await c.delete(url);
    now = list;
    (await worker)?.active?.postMessage('list');
  };
  const recall = async () => {
    const kept = await (await store()).match(at('list'));
    now = kept ? await kept.json() : null;
  };
  const missing = async (list, paths = Object.keys(list.files)) => {
    const have = await stored();
    return paths.filter(p => !have.has(at(list.files[p][0])));
  };
  const megabytes = (list, paths) => Math.max(1, Math.ceil(paths.reduce((sum, p) => sum + list.files[p][1], 0) / 1e6));
  /// What an update brings: the code, new versions of what is here already,
  /// and everything for players who have the whole game.
  const wanted = async () => {
    const have = await stored(), old = now?.files ?? {};
    const whole = now && Object.values(old).every(f => have.has(at(f[0])));
    const paths = Object.keys(next.files);
    return missing(next, paths.filter(p => whole || core(p) || (old[p] && have.has(at(old[p][0])))));
  };
  const refresh = async () => {
    if (busy || !(now || next)) return;
    if (next) {
      const paths = await wanted();
      state = paths.length ? `new:${megabytes(next, paths)}` : 'ready';
    } else {
      const paths = await missing(now);
      state = paths.length ? `part:${megabytes(now, paths)}` : 'full';
    }
  };
  /// One download at a time; whatever happens, `state` is right afterwards.
  const during = async (name, work) => {
    if (busy) return;
    busy = true; state = `${name}:0`;
    try { await work(share => { state = `${name}:${Math.floor(share * 20) * 5}`; }); } catch (e) { console.warn(e); }
    busy = false;
    await refresh().catch(() => {});
  };
  const look = async () => {
    if (busy) return;
    const { commit } = await json('./version.json', 'no-store');
    if (commit === BUILD) next = null;
    else if (commit !== next?.commit) {
      const list = await json(`./files.json?v=${commit}`, 'no-store');
      next = list.commit === commit ? list : null;
    }
  };
  /// The first visit, or a page that came past the worker: keep this build.
  const adopt = async () => {
    const list = await json(`./files.json?v=${BUILD}`, 'no-store');
    if (list.commit !== BUILD) return;
    const loaded = () => {
      const urls = new Map([['index.html', location.href.split('#')[0]]]);
      for (const { name } of performance.getEntriesByType('resource'))
        if (name.startsWith(here)) urls.set(decodeURIComponent(name.split(/[?#]/)[0].slice(here.length)), name);
      return urls;
    };
    // Twice: more was loaded meanwhile.
    for (let i = 0; i < 2; i++) {
      const urls = loaded();
      await get(list, Object.keys(list.files).filter(p => core(p) || urls.has(p)), urls);
    }
    await use(list);
  };

  window.offlineAll = () => during('getting', async told => {
    navigator.storage?.persist?.().catch(() => {});
    await get(now, Object.keys(now.files), undefined, told);
  });
  window.offlineUpdate = () => during('updating', async told => get(next, await wanted(), undefined, told));
  window.offlineRestart = async () => { if (next && !busy) { await use(next); location.reload(); } };
  /// The game does not run. Take a newer version if there is one.
  window.offlineRescue = async () => {
    try {
      if (!next) await look();
      if (!next) return;
      if (!now) await recall();
      await window.offlineUpdate();
      if (state === 'ready') await window.offlineRestart();
    } catch (e) { console.warn(e); }
  };
  /// Called once the game has started.
  window.offlineReady = async () => {
    try {
      await recall();
      // Let the first scene finish loading, it goes first.
      for (let seen = -1, n; seen !== (n = performance.getEntriesByType('resource').length); seen = n)
        await new Promise(r => setTimeout(r, 3000));
      if (now?.commit !== BUILD) await adopt();
    } catch (e) { console.warn(e); }
    const again = () => look().catch(() => {}).then(refresh).catch(() => {});
    await again();
    let last = Date.now();
    document.addEventListener('visibilitychange', () => {
      if (!document.hidden && Date.now() - last > 30 * 60e3) { last = Date.now(); again(); }
    });
    setInterval(() => { if (!document.hidden) refresh().catch(() => {}); }, 60e3);
  };
  // The game asks for `state` all the time. If it stops although the page is
  // visible, it has broken down, and nobody could press the update button.
  setInterval(() => {
    quiet = document.hidden ? 0 : quiet + 1;
    if (quiet === 12) window.offlineRescue();
  }, 5000);
})();
