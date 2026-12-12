// Browser transport only; byte counts come from the response stream.
export async function fetchAsset(url, { label, expectedBytes, maxBytes = 256 * 1024 * 1024, report = () => {}, response: suppliedResponse, retainBytes = true, onError = () => {} } = {}) {
  let loaded = 0, total = null;
  const update = phase => report({ label, loaded, total, phase });
  update('connecting');
  try {
    if (!Number.isSafeInteger(maxBytes) || maxBytes <= 0 ||
        (expectedBytes !== undefined && (!Number.isSafeInteger(expectedBytes) || expectedBytes < 0 || expectedBytes > maxBytes)))
      throw Error(`${label}: invalid download size limit`);
    const response = suppliedResponse ?? await fetch(url);
    if (!response.ok) throw Error(`${label}: HTTP ${response.status}`);
    const size = expectedBytes ?? response.headers.get('x-asset-bytes') ??
      (!response.headers.get('content-encoding') ? response.headers.get('content-length') : null);
    total = Number(size) > 0 ? Number(size) : null;
    if (total !== null && (!Number.isSafeInteger(total) || total > maxBytes)) {
      onError(Error(`${label}: download exceeds size limit`));
      await response.body?.cancel();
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
          if (buffer) {
            if (loaded + value.byteLength > buffer.length) throw Error(`${label}: unexpected download size`);
            buffer.set(value, loaded);
          } else if (retainBytes) chunks.push(value);
          loaded += value.byteLength;
          if (performance.now() - last > 80) { update('downloading'); last = performance.now(); }
        }
      } catch (error) {
        onError(error);
        await reader.cancel().catch(() => {});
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
  } catch (error) { onError(error); report({ label, loaded, total, phase: 'error', error: String(error.message || error) }); throw error; }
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
export async function loadWasm(init, url, label, report) {
  const controller = new AbortController();
  let finished = false;
  const progressReport = event => { if (!finished) report(event); };
  try {
    report({ label, loaded: 0, total: null, phase: 'connecting' });
    const response = await fetch(url, { signal: controller.signal });
    if (!response.ok) throw Error(`${label}: HTTP ${response.status}`);
    // Give wasm-bindgen the original response: compilation can overlap the
    // transfer and the browser can cache compiled code by its response URL.
    // The progress branch counts bytes without retaining another module copy.
    const progress = fetchAsset(url, { label, report: progressReport, response: response.clone(),
      retainBytes: false, onError: () => controller.abort() });
    const [runtime, loaded] = await Promise.all([init({ module_or_path: response }), progress]);
    finished = true;
    report({ label, loaded, total: loaded, phase: 'ready' });
    return runtime;
  } catch (error) {
    finished = true;
    controller.abort();
    report({ label, phase: 'error', error: String(error.message || error) });
    throw error;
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
    row.element.dataset.phase = phase;
    const sizes = total ? `${format(loaded)} / ${format(total)}` : format(loaded);
    row.value.textContent = phase === 'downloading' ? `${sizes}${total ? ` · ${Math.floor(loaded / total * 100)}%` : ''}` :
      phase === 'downloaded' ? `${sizes} · Downloaded` :
      phase === 'ready' ? `${format(loaded)} · Ready` :
      phase === 'cached' ? `${format(loaded)} · From device cache` :
      phase === 'initializing' ? 'Initializing…' : phase === 'error' ? error : phase === 'connecting' ? 'Connecting…' : 'Waiting';
    if ((phase === 'downloading' && total) || ['downloaded', 'cached', 'ready', 'initializing'].includes(phase)) row.bar.value = total ? loaded / total : 1;
    else row.bar.removeAttribute('value');
    // Announce phase changes, not every network chunk. Individual progress
    // elements retain the exact transfer values, even while Rust initializes.
    if (status) {
      const phases = [...rows.values()].map(row => row.element.dataset.phase);
      const message = phases.includes('downloading') ? 'Downloading game…'
        : phases.some(phase => ['downloaded', 'initializing', 'ready'].includes(phase)) ? 'Starting game…'
        : 'Connecting…';
      if (status.textContent !== message) status.textContent = message;
    }
  };
  labels.forEach(label => report({ label }));
  return report;
}
