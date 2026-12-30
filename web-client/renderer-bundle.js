// The versioned release selector pins all pairs together. A page that's been
// open through a deployment must never mix two generations of glue and WASM.
const releaseBundles = null;

export async function selectRendererBundle({ fetch, navigator, url, pixelsOnly = false, bundles = releaseBundles }) {
  const fallback = { module: './crystal-bevy.js', binary: './crystal-bevy_bg.wasm' };
  if (pixelsOnly) return bundles?.webgl ?? fallback;
  const params = new URL(url).searchParams;
  // Local dual-view previews also support the original two-backend manifest.
  if (!bundles) {
    try {
      const response = await fetch('./renderer-bundles.json');
      if (!response.ok) return fallback;
      bundles = await response.json();
    } catch { return fallback; }
  }
  if (bundles.voxel && params.get('view') !== '3d') return bundles.webgl;
  // Bevy compiles different uniform layouts for WebGL and WebGPU. If the
  // adapter is unavailable, use the WebGL build of the *same* view.
  const gl = bundles.voxel ?? bundles.webgl ?? fallback;
  if (params.get('renderer') === 'webgl' || !bundles.webgpu) return gl;
  try {
    if (await navigator.gpu?.requestAdapter()) return bundles.webgpu;
  } catch { /* The browser can deny adapter access. */ }
  return gl;
}
