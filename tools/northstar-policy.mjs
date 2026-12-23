// Final staging step. Keep this manifest beside the private server input.
// Parse HTML without executing scripts or fetching any external resources.
import { createHash } from 'node:crypto';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { join, relative, resolve, sep } from 'node:path';
import { JSDOM } from 'jsdom';

function hashes(nodes) {
  return [...new Set(Array.from(nodes, node =>
    createHash('sha256').update(node.textContent).digest('base64')))];
}

function validateMarkup(root, path, insideGuide = false) {
  if (root.querySelector('base, object, embed, iframe[srcdoc]') ||
      (insideGuide && root.querySelector('script, style, iframe, link, meta, form, template, svg foreignObject'))) {
    throw new Error('Unexpected active content in ' + path);
  }
  for (const node of root.querySelectorAll('*')) {
    for (const name of node.getAttributeNames()) {
      if (/^on/i.test(name)) throw new Error('Inline event handler in ' + path);
      if (!insideGuide || !/^(?:src|href|xlink:href|poster|action|formaction|srcset)$/i.test(name)) continue;
      const value = node.getAttribute(name);
      if (value.startsWith('#')) continue;
      const url = new URL(value, 'https://northstar.invalid' + path);
      if (url.protocol !== 'https:' || url.username || url.password ||
          (url.origin !== 'https://northstar.invalid' && node.localName !== 'a')) {
        throw new Error('Unexpected guide URL in ' + path);
      }
    }
  }
}

export function documentPolicy(html, path) {
  const dom = new JSDOM(html);
  try {
    const { document } = dom.window;
    validateMarkup(document, path);
    for (const template of document.querySelectorAll('template')) {
      validateMarkup(template.content, path, true);
    }
    const scripts = document.querySelectorAll('script:not([src]):not([type="application/json"]):not([type="application/octet-stream"])');
    const policy = { scripts: hashes(scripts), styles: hashes(document.querySelectorAll('style')) };
    if ((path === '/index.html' || path.startsWith('/pokedex/')) &&
        /^[a-f0-9]{32}$/.test(document.querySelector('meta[name="northstar-analytics"]')?.content))
      policy.analytics = true;
    return policy;
  } finally {
    dom.window.close();
  }
}

export async function writePolicy(root, output) {
  const outside = relative(resolve(root), resolve(output));
  if (!outside.startsWith('..' + sep)) throw new Error('Policy must be outside the web root');
  const files = [];
  const documents = Object.create(null);
  async function visit(directory, prefix) {
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const name = entry.name;
      if (name.startsWith('.') || /[\\\x00-\x1f%?#]/.test(name) || entry.isSymbolicLink()) {
        throw new Error('Invalid public file ' + name);
      }
      const path = join(directory, name);
      const url = prefix + encodeURIComponent(name);
      if (entry.isDirectory()) {
        await visit(path, url + '/');
        continue;
      }
      if (!entry.isFile()) throw new Error('Invalid public entry ' + url);
      // The server negotiates compressed representations on the original URL.
      if (name.endsWith('.gz')) continue;
      if (/\.(?:crystalpack|crystalsave|pem|key|map|log|tmp|bak|sh)$/i.test(name) ||
          /(?:^|[.-])test\./.test(name)) throw new Error('Private file in release ' + url);
      if (name.endsWith('.html')) {
        documents[url] = documentPolicy(await readFile(path, 'utf8'), url);
      }
      files.push(url);
    }
  }
  await visit(root, '/');
  if (!documents['/index.html'] || !documents['/player.html']) throw new Error('Missing public entry point');
  const { raw, hosted, content } = JSON.parse(await readFile(new URL('./northstar-release.json', import.meta.url)));
  await writeFile(output, JSON.stringify({ files: files.sort(), documents, raw, hosted, content }),
    { flag: 'wx', mode: 0o600 });
}

if (import.meta.main) {
  const [, , root, output] = process.argv;
  if (!root || !output) throw new Error('Usage: northstar-policy.mjs WEB_ROOT PRIVATE_POLICY');
  await writePolicy(root, output);
}
