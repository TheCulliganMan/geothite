// The Pokédex and Explorer share the same Rust-produced recordings.
export function loadCry(url) {
  // The number on the card can change. Use the species ID from the media URL.
  return loadRecording('CRY_' + /\/(MN_\d{3})\.wav$/.exec(url)?.[1]);
}

export async function loadRecording(id) {
  if (!/^(CRY_MN_\d{3}|SFX_[A-Z0-9_]+)$/.test(id)) throw new Error('Unknown recording');
  const payload = await new Promise((resolve, reject) => {
    const part = document.createElement('script');
    part.src = '/northstar/sounds/Recordings/' + id + '.js';
    part.onload = () => { resolve(part.wav); part.remove(); };
    part.onerror = () => { reject(new Error('Missing recording')); part.remove(); };
    document.head.append(part);
  });
  const bytes = Uint8Array.fromBase64 ? Uint8Array.fromBase64(payload) : Uint8Array.from(atob(payload), c => c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Blob([await new Response(stream).arrayBuffer()], { type: 'audio/wav' });
}
