// Bound silence before headers and between chunks, never total transfer time.
// The streaming compiler and its progress reader share one fetch signal.
function watchDownload(label, idleMs) {
  const controller = new AbortController();
  let timer;
  const stop = () => clearTimeout(timer);
  const reset = () => {
    if (!idleMs || controller.signal.aborted) return;
    stop();
    timer = setTimeout(() => {
      controller.abort(Error(`${label} download stalled. Check your connection and try again.`));
    }, idleMs);
  };
  reset();
  return { controller, reset, stop };
}

// Browser transport only; byte counts come from the response stream.
export async function fetchAsset(url, {
  label, expectedBytes, maxBytes = 256 * 1024 * 1024, report = () => {},
  response: suppliedResponse, retainBytes = true, onError = () => {},
  idleMs = 0, download = watchDownload(label, idleMs),
} = {}) {
  let loaded = 0, total = null;
  const update = phase => report({ label, loaded, total, phase });
  const { signal } = download.controller;
  try {
    update('connecting');
    if (!Number.isSafeInteger(maxBytes) || maxBytes <= 0 ||
        (expectedBytes !== undefined && (!Number.isSafeInteger(expectedBytes) || expectedBytes < 0 || expectedBytes > maxBytes)))
      throw Error(`${label}: invalid download size limit`);
    const response = suppliedResponse ?? await fetch(url, { signal });
    download.reset();
    if (!response.ok) throw Error(`${label}: HTTP ${response.status}`);
    const size = expectedBytes ?? response.headers.get('x-asset-bytes') ??
      (!response.headers.get('content-encoding') ? response.headers.get('content-length') : null);
    total = Number(size) > 0 ? Number(size) : null;
    if (total !== null && (!Number.isSafeInteger(total) || total > maxBytes)) {
      void response.body?.cancel().catch(() => {});
      throw Error(`${label}: download exceeds size limit`);
    }
    const buffer = retainBytes && total ? new Uint8Array(total) : null;
    const chunks = [];
    let last = 0;
    if (response.body) {
      const reader = response.body.getReader();
      try {
        while (true) {
          const { done, value } = await reader.read();
          if (done) break;
          if (loaded + value.byteLength > maxBytes) throw Error(`${label}: download exceeds size limit`);
          if (total !== null && loaded + value.byteLength > total) throw Error(`${label}: unexpected download size`);
          if (buffer) buffer.set(value, loaded);
          else if (retainBytes) chunks.push(value);
          loaded += value.byteLength;
          const now = performance.now();
          if (value.byteLength && now - last > 80) {
            download.reset();
            update('downloading');
            last = now;
          }
        }
      } catch (error) {
        // A cloned stream can wait for the compiler before cancellation settles.
        void reader.cancel().catch(() => {});
        throw error;
      } finally { reader.releaseLock(); }
    } else {
      const bytes = new Uint8Array(await response.arrayBuffer());
      if (bytes.byteLength > maxBytes) throw Error(`${label}: download exceeds size limit`);
      if (buffer) buffer.set(bytes); else if (retainBytes) chunks.push(bytes);
      loaded = bytes.byteLength;
    }
    if (total !== null && loaded !== total) throw Error(`${label}: incomplete download (${loaded} / ${total} bytes)`);
    if (!retainBytes) { update('downloaded'); return loaded; }
    const bytes = buffer || new Uint8Array(loaded);
    let offset = 0;
    for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
    update('downloaded');
    return bytes;
  } catch (error) {
    const failure = signal.reason ?? error;
    onError(failure);
    report({ label, loaded, total, phase: 'error', error: String(failure.message || failure) });
    throw failure;
  } finally {
    download.stop();
  }
}
// Dataset identity, not a reusable file URL, keys the persistent large assets.
const CONNECTOME_CACHE = 'flygon-connectome-v1';
function cacheKey(url, graphId) {
  const key = new URL(url, globalThis.location.href);
  key.searchParams.set('graph', graphId);
  return key.href;
}
export async function fetchConnectomeAsset(url, options) {
  const { graphId, expectedBytes, label, report = () => {} } = options;
  try {
    const cache = await caches.open(CONNECTOME_CACHE);
    const response = await cache.match(cacheKey(url, graphId));
    if (response) {
      const bytes = new Uint8Array(await response.arrayBuffer());
      if (bytes.byteLength === expectedBytes) {
        report({ label, loaded: bytes.length, total: bytes.length, phase: 'cached' });
        return { bytes, cached: true };
      }
      await cache.delete(cacheKey(url, graphId));
    }
  } catch { /* Cache storage is optional in private/restricted browsers. */ }
  return { bytes: await fetchAsset(url, options), cached: false };
}
export async function storeConnectomeAsset(url, graphId, bytes) {
  try {
    const cache = await caches.open(CONNECTOME_CACHE);
    await cache.put(cacheKey(url, graphId), new Response(bytes, {
      headers: { 'Content-Type': 'application/octet-stream', 'Content-Length': String(bytes.length) },
    }));
    return true;
  } catch { return false; }
}
export async function evictConnectome(graphId) {
  try {
    const cache = await caches.open(CONNECTOME_CACHE);
    for (const key of await cache.keys()) {
      if (new URL(key.url).searchParams.get('graph') === graphId) await cache.delete(key);
    }
  } catch { /* The network path still works without storage. */ }
}
export async function pruneConnectomeCache(graphId) {
  try {
    const cache = await caches.open(CONNECTOME_CACHE);
    for (const key of await cache.keys()) {
      if (new URL(key.url).searchParams.get('graph') !== graphId) await cache.delete(key);
    }
  } catch { /* Best-effort cleanup after the current dataset has been stored. */ }
}
// Separate caches keep switching views from evicting the other renderer.
async function gameCache(url, digest, maxBytes) {
  if (!/^[a-f0-9]{64}$/.test(digest) || !globalThis.crypto?.subtle) return;
  const key = new URL(url, location.href);
  const match = /^\/(realtime-clock\.browser\.crystalpack|crystal-(bevy(?:-voxel|-webgpu)?|audio)-[a-f0-9]{64}\.wasm)$/.exec(key.pathname);
  if (!match || key.origin !== location.origin || key.search || key.hash) return;
  key.searchParams.set('sha256', digest);
  const validate = async bytes => {
    const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
    return hash.every((v, i) => v === parseInt(digest.slice(i * 2, i * 2 + 2), 16));
  };
  let cache;
  try {
    cache = await caches.open('northstar-public-v1-' + (match[2] || 'pack'));
    const response = await cache.match(key);
    if (response) {
      const bytes = await fetchAsset(key, { response, label: match[2] || 'Game data', maxBytes });
      if (await validate(bytes)) return { bytes };
      await cache.delete(key);
    }
  } catch { /* Storage can be disabled independently of the HTTP cache. */ }
  return {
    async store(bytes) {
      if (!await validate(bytes)) throw Error('Game files changed. Reload Northstar to try again.');
      if (!cache) return;
      try {
        const old = await cache.keys();
        await cache.put(key, new Response(bytes, { headers: { 'Content-Length': String(bytes.length) } }));
        // Keep the previous entry until its verified replacement is durable.
        for (const entry of old) if (entry.url !== key.href) await cache.delete(entry);
      } catch { /* Private mode and full disks must not block play. */ }
    },
  };
}

export async function loadPack(url, options, digest) {
  const entry = await gameCache(url, digest);
  if (entry?.bytes) {
    const loaded = entry.bytes.length;
    options.report?.({ label: options.label, loaded, total: loaded, phase: 'cached' });
    return entry.bytes;
  }
  const bytes = await fetchAsset(url, options);
  await entry?.store(bytes);
  return bytes;
}

export async function loadWasm(init, url, label, report, { idleMs = 0, digest } = {}) {
  // Only the signed release's on-demand 3D engines include the scenery and
  // battle meshes. Keep the smaller bound for the classic client and audio.
  const largeRenderer = /^[a-f0-9]{64}$/.test(digest) &&
    /^\.\/crystal-bevy-(?:voxel|webgpu)-[a-f0-9]{64}\.wasm$/.test(url);
  const maxBytes = largeRenderer ? 512 * 1024 * 1024 : undefined;
  const entry = await gameCache(url, digest, maxBytes);
  if (entry?.bytes) {
    const loaded = entry.bytes.length;
    report({ label, loaded, total: loaded, phase: 'cached' });
    return init({ module_or_path: entry.bytes });
  }
  const download = watchDownload(label, idleMs);
  const { controller } = download;
  let finished = false;
  const progressReport = event => {
    if (!finished && event.phase !== 'error' && event.phase !== 'connecting') report(event);
  };
  try {
    report({ label, loaded: 0, total: null, phase: 'connecting' });
    const response = await fetch(url, { signal: controller.signal });
    if (!response.ok) throw Error(`${label}: HTTP ${response.status}`);
    // Compile in parallel with the transfer. A pinned module may only
    // instantiate after the decoded bytes match this release.
    // Retain the progress branch only for a pinned release cache fill.
    const progress = fetchAsset(url, { label, report: progressReport, response: response.clone(),
      retainBytes: Boolean(entry), maxBytes, download, onError: error => controller.abort(error) });
    const compile = entry
      ? (WebAssembly.compileStreaming && response.headers.get('content-type') === 'application/wasm'
        ? WebAssembly.compileStreaming(response)
        : response.arrayBuffer().then(bytes => WebAssembly.compile(bytes)))
      : Promise.resolve().then(() => init({ module_or_path: response }));
    const [runtime, result] = await Promise.all([compile, progress]);
    await entry?.store(result);
    const initialized = entry ? await init({ module_or_path: runtime }) : runtime;
    const loaded = entry ? result.byteLength : result;
    finished = true;
    report({ label, loaded, total: loaded, phase: 'ready' });
    return initialized;
  } catch (error) {
    finished = true;
    const failure = controller.signal.reason ?? error;
    controller.abort(failure);
    report({ label, phase: 'error', error: String(failure.message || failure) });
    throw failure;
  } finally {
    download.stop();
  }
}
export function mountAssetProgress(container, labels, status) {
  const { ownerDocument: document } = container;
  const rows = new Map();
  const format = bytes => `${(bytes / 1048576).toFixed(1)} MiB`;
  const report = ({ label, loaded = 0, total = null, phase = 'waiting', error }) => {
    let row = rows.get(label);
    if (!row) {
      const element = document.createElement('div'); element.className = 'asset-progress';
      const name = document.createElement('strong'); name.textContent = label;
      const value = document.createElement('span');
      const bar = document.createElement('progress'); bar.max = 1; bar.setAttribute('aria-label', label);
      element.append(name, value, bar); container.append(element);
      row = { element, value, bar }; rows.set(label, row);
    }
    if (row.element.dataset.phase === 'cached' && ['initializing', 'ready'].includes(phase)) return;
    row.element.dataset.phase = phase;
    const sizes = total ? `${format(loaded)} / ${format(total)}` : format(loaded);
    row.value.textContent = phase === 'downloading' ? `${sizes}${total ? ` · ${Math.floor(loaded / total * 100)}%` : ''}` :
      phase === 'downloaded' ? `${sizes} · Downloaded` :
      phase === 'ready' ? `${format(loaded)} · Ready` :
      phase === 'cached' ? `${format(loaded)} · Cached` :
      phase === 'initializing' ? 'Initializing…' : phase === 'error' ? error : phase === 'connecting' ? 'Connecting…' : 'Waiting';
    if ((phase === 'downloading' && total) || ['downloaded', 'cached', 'ready', 'initializing'].includes(phase)) row.bar.value = total ? loaded / total : 1;
    else row.bar.removeAttribute('value');
    // Announce phase changes, not every network chunk. Individual progress
    // elements retain the exact transfer values, even while Rust initializes.
    if (status) {
      const phases = [...rows.values()].map(row => row.element.dataset.phase);
      const message = phases.includes('downloading') ? 'Downloading game…'
        : phases.some(phase => ['downloaded', 'initializing', 'ready', 'cached'].includes(phase)) ? 'Starting game…'
        : 'Connecting…';
      if (status.textContent !== message) status.textContent = message;
    }
  };
  labels.forEach(label => report({ label }));
  return report;
}
