// The Pokédex and Explorer share the same Rust-produced recordings.
export function loadCry(url) {
  // The number on the card can change. Use the species ID from the media URL.
  return loadRecording('CRY_' + /\/(MN_\d{3})\.wav$/.exec(url)?.[1]);
}

export async function loadRecording(id) {
  if (!/^(CRY_MN_\d{3}|SFX_[A-Z0-9_]+)$/.test(id)) throw new Error('Unknown recording');
  return new Blob([await recordingBytes(id)], { type: 'audio/wav' });
}

function byteLimit(max) {
  let total = 0;
  return new TransformStream({
    transform(chunk, controller) {
      total += chunk.byteLength;
      if (total > max) throw new Error('Recording exceeds the size limit');
      controller.enqueue(chunk);
    },
  });
}

export async function recordingBytes(id, checksum) {
  if (!/^[\w-]+$/.test(id)) throw new Error('Unknown recording');
  const path = '/northstar/sounds/Recordings/' + id + '.wavz';
  const version = checksum ? '?v=' + encodeURIComponent(checksum) : '';
  const response = await fetch(path + version, {
    redirect: 'error', mode: 'same-origin', credentials: 'omit', signal: AbortSignal.timeout(60000),
  });
  if (!response.ok || !response.body) throw new Error('Missing recording');
  // Match the exporter's decoded limit and allow for gzip overhead.
  const stream = response.body.pipeThrough(byteLimit(65 * 1024 * 1024))
    .pipeThrough(new DecompressionStream('gzip')).pipeThrough(byteLimit(64 * 1024 * 1024));
  return new Response(stream).arrayBuffer();
}
