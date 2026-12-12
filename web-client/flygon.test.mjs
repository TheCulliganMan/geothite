import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import { mountNeuronExplorer } from "./flygon-view.js";

const html = readFileSync(new URL("./flygon.html", import.meta.url), "utf8");
const cell = {
  id: "720575940615796075", kind: "MBON01", class: "intrinsic",
  transmitter: "GABA", side: "left", position: [1, 2, 3],
};
const matches = [
  { index: 3, cell, spikes: 1 },
  { index: 7, cell: { ...cell, side: "right", id: "720575940615796076" }, spikes: 0 },
];
const flush = () => new Promise(resolve => setImmediate(resolve));

function fixture(t, find = async () => matches) {
  const { window } = new JSDOM(html, { url: "https://geothite.test/flygon" });
  t.after(() => window.close());
  const { document } = window;
  const $ = id => document.getElementById(id);
  window.HTMLElement.prototype.scrollIntoView = () => {};
  window.matchMedia = () => ({ matches: true });
  const panel = mountNeuronExplorer(document, {
    find,
    select: async index => panel.inspect({
      index, cell, incoming: 2, outgoing: 1, omitted_missing_somas: 0,
      edges: [
        { source: 8, target: index, contacts: 12, weight_mv: -0.5 },
        { source: 9, target: index, contacts: 4, weight_mv: 0.25 },
        { source: index, target: 11, contacts: 2, weight_mv: 0.125 },
      ],
    }),
  });
  panel.reset(125000);
  const submit = term => { $("cell-query").value = term; $("cell-search").requestSubmit(); };
  const key = (element, key) => element.dispatchEvent(new window.KeyboardEvent("keydown", { key, bubbles: true }));
  return { $, window, document, panel, submit, key };
}

test("full source IDs stay exact and local filters combine terms without extra worker calls", async t => {
  const requests = [];
  const { $, window, document, submit, key } = fixture(t, async query => { requests.push(query); return matches; });
  key(document.body, "/");
  assert.equal(document.activeElement.id, "cell-query");
  submit(cell.id);
  await flush();
  const list = $("cell-results");
  assert.equal(list.children.length, 2);
  assert.ok(list.firstChild.textContent.includes(cell.id));
  key(list.firstChild, "End");
  assert.equal(document.activeElement, list.lastChild);
  $("cell-filter").value = "right gaba";
  $("cell-filter").dispatchEvent(new window.Event("input"));
  assert.equal(list.children.length, 1);
  assert.equal(list.firstChild.dataset.index, "7");
  assert.deepEqual(requests, [cell.id]);
  assert.equal($("suggestions").firstChild.textContent, cell.id);
  assert.deepEqual(JSON.parse(window.localStorage.getItem("flygon.recent-cell-queries")), [cell.id]);
  $("forget-queries").click();
  assert.deepEqual(JSON.parse(window.localStorage.getItem("flygon.recent-cell-queries")), []);
});

test("matches and links select the viewer index, allow backtracking and follow canvas clear", async t => {
  const { $, document, panel, submit } = fixture(t);
  submit("MBON");
  await flush();
  const first = $("cell-results").firstChild;
  first.click();
  await flush();
  assert.equal($("neuron").value, "3");
  assert.equal(first.getAttribute("aria-current"), "true");
  assert.equal(document.activeElement.id, "neighborhood-title");
  assert.equal($("edge-results").children.length, 2);
  $("outgoing").click();
  assert.equal($("edge-results").children.length, 1);
  $("edge-results").firstChild.click();
  await flush();
  assert.equal($("neuron").value, "11");
  $("previous-cell").click();
  await flush();
  assert.equal(JSON.parse($("inspection").textContent).index, 3);
  $("back-to-results").click();
  assert.equal(document.activeElement, first);
  panel.inspect(null);
  assert.ok($("cell-details").hidden && $("previous-cell").hidden);
  assert.equal(first.getAttribute("aria-current"), "false");
  assert.deepEqual(JSON.parse($("inspection").textContent), matches);
});

test("an old search cannot overwrite a newer one or a reloaded connectome", async t => {
  const pending = new Map();
  const { $, submit, panel } = fixture(t, query => new Promise(resolve => pending.set(query, resolve)));
  submit("older");
  submit("newer");
  pending.get("newer")([]);
  pending.get("older")(matches);
  await flush();
  assert.match($("cell-count").textContent, /No matches for .*newer/);
  assert.ok($("cell-results").hidden);
  submit("old graph");
  panel.reset();
  pending.get("old graph")(matches);
  await flush();
  assert.ok($("cell-results").hidden && $("find").disabled && $("inspect").disabled);
  assert.equal($("inspection").textContent, "");
});
