// Pointer/DOM transport only. Geometry, projection, picking and pixels are Rust.
export function createViewer(canvas, { command, inspect, report, onProgress = () => {} }) {
  const worker = new Worker("./flygon-view-worker.js", { type: "module" });
  const pending = new Map();
  let sequence = 0,
    ready = false,
    rendering = false,
    dirty = false,
    lastFrame,
    scheduled = false,
    activityAt = -Infinity,
    lastDraw = 0;
  const reducedMotion = matchMedia("(prefers-reduced-motion: reduce)");
  let camera = { yaw: 0, pitch: 0, zoom: 1 };
  function motionEnabled() {
    return $("animate-brain").checked && !reducedMotion.matches;
  }
  function schedule() {
    if (scheduled || rendering || !ready || document.hidden) return;
    scheduled = true;
    requestAnimationFrame(draw);
  }
  let yaw = 0,
    pitch = 0,
    zoom = 1,
    style = {},
    selected = -1;
  const pointers = new Map();
  let moved = false,
    pinchDistance = 0;
  function call(kind, data = {}, transfer = []) {
    return new Promise((resolve, reject) => {
      const id = ++sequence;
      pending.set(id, { resolve, reject });
      worker.postMessage({ id, kind, ...data }, transfer);
    });
  }
  worker.onmessage = ({ data }) => {
    if (data.kind === "asset-progress") { onProgress(data.progress); return; }
    const p = pending.get(data.id);
    if (!p) return;
    pending.delete(data.id);
    data.error ? p.reject(Error(data.error)) : p.resolve(data.result);
  };
  worker.onerror = (e) => {
    ready = false;
    for (const p of pending.values()) p.reject(Error(e.message));
    pending.clear();
    report(e.message);
  };
  const $ = (id) => document.getElementById(id);
  function parameters() {
    const rect = canvas.getBoundingClientRect(),
      ratio = Math.min(devicePixelRatio || 1, 1.5);
    return {
      width: Math.max(1, Math.min(1200, Math.round(rect.width * ratio))),
      height: Math.max(1, Math.min(1200, Math.round(rect.height * ratio))),
      ...camera,
      motion: motionEnabled(),
      activityAge: Number.isFinite(activityAt)
        ? Math.max(0, (performance.now() - activityAt) / 1000)
        : 10,
      group: $("population").value,
      style: { ...style, color_mode: $("brain-color").value, show_activity_edges: $("connections").checked },
    };
  }
  function changed() {
    yaw =
      ((((yaw + Math.PI) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI)) -
      Math.PI;
    pitch = Math.max(-Math.PI / 2, Math.min(Math.PI / 2, pitch));
    zoom = Math.max(0.4, Math.min(4, zoom));
    $("yaw").value = yaw;
    $("pitch").value = pitch;
    $("view-scale").textContent = `${zoom.toFixed(1)}×`;
    dirty = true;
    schedule();
  }
  async function draw(now) {
    scheduled = false;
    if (!ready || rendering || document.hidden) return;
    const dt = Math.min(0.1, (now - lastDraw) / 1000);
    lastDraw = now;
    const blend = motionEnabled() ? 1 - Math.exp(-18 * dt) : 1;
    const angle = Math.atan2(
      Math.sin(yaw - camera.yaw), Math.cos(yaw - camera.yaw),
    );
    camera.yaw += angle * blend;
    camera.pitch += (pitch - camera.pitch) * blend;
    camera.zoom += (zoom - camera.zoom) * blend;
    const moving = Math.abs(angle) + Math.abs(pitch - camera.pitch)
      + Math.abs(zoom - camera.zoom) > 0.001;
    if (!moving) camera = { yaw, pitch, zoom };
    if (!dirty && !moving && !(motionEnabled() && now - activityAt < 3000)) return;
    dirty = false;
    rendering = true;
    const frame = parameters();
    try {
      const r = await call("render", frame);
      if (canvas.width !== r.width) canvas.width = r.width;
      if (canvas.height !== r.height) canvas.height = r.height;
      canvas
        .getContext("2d", { alpha: false })
        .putImageData(
          new ImageData(
            new Uint8ClampedArray(r.pixels.buffer),
            r.width,
            r.height,
          ),
          0,
          0,
        );
      lastFrame = frame;
      canvas.dataset.renderMs = r.wall_ms.toFixed(1);
      canvas.dataset.yaw = frame.yaw.toFixed(3);
      canvas.dataset.pitch = frame.pitch.toFixed(3);
      canvas.dataset.frames = String(Number(canvas.dataset.frames || 0) + 1);
    } catch (e) {
      report(e.message);
    } finally {
      rendering = false;
      if (dirty || moving || (motionEnabled() && performance.now() - activityAt < 3000))
        schedule();
    }
  }
  async function select(index) {
    if (!ready) return;
    selected = index;
    if (index < 0) {
      await call("select", { index: -1, edges: [] });
      if (selected !== index) return;
      $("selection").hidden = true;
      $("connection-note").textContent = "Select a neuron to explore its strongest incoming and outgoing connections.";
      inspect(null);
    } else {
      const r = await command("connections", { index });
      if (selected !== index) return;
      await call("select", {
        index,
        edges: $("connections").checked ? r.edges : [],
      });
      if (selected !== index) return;
      $("selection").hidden = false;
      $("selected-name").textContent =
        r.cell.kind || r.cell.class || "Source neuron";
      $("selected-id").textContent =
        `${r.cell.id} · ${r.cell.transmitter || "unassigned transmitter"}`;
      $("selected-links").textContent =
        `${Math.min(r.incoming, 48)} / ${r.incoming} incoming · ${Math.min(r.outgoing, 48)} / ${r.outgoing} outgoing`;
      $("connection-note").textContent =
        `Strongest 48 per direction · ${r.omitted_missing_somas} links lack soma coordinates. Curves join somas, not axon paths; brighter links have more contacts. Green pulses mark source spikes; travel timing is illustrative.`;
      inspect(r);
    }
    changed();
  }
  canvas.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 && e.pointerType === "mouse") return;
    canvas.focus({ preventScroll: true });
    canvas.setPointerCapture(e.pointerId);
    if (!pointers.size) moved = false;
    pointers.set(e.pointerId, {
      x: e.clientX,
      y: e.clientY,
      startX: e.clientX,
      startY: e.clientY,
    });
    pinchDistance = 0;
  });
  canvas.addEventListener("pointermove", (e) => {
    const old = pointers.get(e.pointerId);
    if (!old) return;
    if (Math.hypot(e.clientX - old.startX, e.clientY - old.startY) > 4)
      moved = true;
    const dx = e.clientX - old.x,
      dy = e.clientY - old.y;
    pointers.set(e.pointerId, { ...old, x: e.clientX, y: e.clientY });
    if (pointers.size === 2) {
      moved = true;
      const [a, b] = [...pointers.values()],
        distance = Math.hypot(a.x - b.x, a.y - b.y);
      if (pinchDistance > 0) zoom *= distance / pinchDistance;
      pinchDistance = distance;
    } else {
      yaw += dx * 0.008;
      pitch += dy * 0.008;
    }
    changed();
  });
  async function release(e) {
    if (!pointers.has(e.pointerId)) return;
    pointers.delete(e.pointerId);
    pinchDistance = 0;
    if (!moved && e.type === "pointerup" && ready && lastFrame) {
      const rect = canvas.getBoundingClientRect();
      try {
        const r = await call("pick", {
          ...lastFrame,
          x: ((e.clientX - rect.left) * lastFrame.width) / rect.width,
          y: ((e.clientY - rect.top) * lastFrame.height) / rect.height,
        });
        await select(r.index);
      } catch (error) {
        report(error.message);
      }
    }
  }
  canvas.addEventListener("pointerup", release);
  canvas.addEventListener("pointercancel", release);
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      zoom *= Math.exp(-Math.max(-100, Math.min(100, e.deltaY)) * 0.002);
      changed();
    },
    { passive: false },
  );
  canvas.addEventListener("keydown", (e) => {
    if (
      ![
        "ArrowLeft",
        "ArrowRight",
        "ArrowUp",
        "ArrowDown",
        "+",
        "=",
        "-",
        "0",
        "Escape",
      ].includes(e.key)
    )
      return;
    e.preventDefault();
    if (e.key === "ArrowLeft") yaw -= 0.12;
    if (e.key === "ArrowRight") yaw += 0.12;
    if (e.key === "ArrowUp") pitch -= 0.12;
    if (e.key === "ArrowDown") pitch += 0.12;
    if (["+", "="].includes(e.key)) zoom *= 1.1;
    if (e.key === "-") zoom /= 1.1;
    if (e.key === "0") {
      yaw = pitch = 0;
      zoom = 1;
    }
    if (e.key === "Escape") select(-1).catch((e) => report(e.message));
    changed();
  });
  $("reset-view").onclick = () => {
    yaw = pitch = 0;
    zoom = 1;
    changed();
  };
  $("clear-selection").onclick = () =>
    select(-1).catch((e) => report(e.message));
  $("connections").onchange = () =>
    select(selected).catch((e) => report(e.message));
  $("population").onchange = changed;
  $("brain-color").onchange = changed;
  $("animate-brain").onchange = changed;
  reducedMotion.addEventListener("change", changed);
  document.addEventListener("visibilitychange", changed);
  $("yaw").oninput = $("pitch").oninput = () => {
    yaw = Number($("yaw").value);
    pitch = Number($("pitch").value);
    changed();
  };
  new ResizeObserver(changed).observe(canvas);
  window.addEventListener("pagehide", () => worker.terminate(), { once: true });
  return {
    async load() {
      ready = false;
      selected = -1;
      const { records } = await command("anatomy");
      await call("load", { records }, [records.buffer]);
      ready = true;
      selected = -1;
      $("selection").hidden = true;
      $("view-empty").hidden = true;
      changed();
    },
    async update() {
      if (!ready) return;
      const { samples, edges } = await command("activity");
      const hasActivity = samples.length > 0;
      await call("activity", { samples, edges }, [samples.buffer]);
      activityAt = hasActivity ? performance.now() : -Infinity;
      changed();
    },
    setStyle(next) {
      style = next;
      changed();
    },
    select,
  };
}

// Searches and neighborhoods come from Brain.find_cells and view_connections.
// Only filter the returned rows here. Never convert a source ID to a JS number.
export function mountNeuronExplorer(document, { find, select }) {
  const $ = id => document.getElementById(id);
  const query = $("cell-query"), filter = $("cell-filter"), index = $("neuron");
  const results = $("cell-results"), edges = $("edge-results");
  const recentKey = "flygon.recent-cell-queries";
  let recent = [], matches = [], selected, search = "", request = 0;
  const history = [];
  try {
    const stored = JSON.parse(document.defaultView.localStorage.getItem(recentKey));
    if (Array.isArray(stored)) recent = stored.filter(v => typeof v === "string" && v.length <= 96).slice(0, 3);
  } catch { /* Browsing storage is optional. */ }

  function shortcuts() {
    $("suggestion-label").textContent = recent.length ? "Recent" : "Try";
    $("forget-queries").hidden = !recent.length;
    const labels = recent.length ? recent : ["PAM01", "MBON01", "PPL101"];
    $("suggestions").replaceChildren(...labels.map(label => {
      const chip = document.createElement("button");
      chip.textContent = label;
      chip.disabled = $("find").disabled;
      chip.onclick = () => { query.value = label; $("cell-search").requestSubmit(); };
      return chip;
    }));
  }
  function remember(queries) {
    recent = queries;
    try {
      document.defaultView.localStorage.setItem(recentKey, JSON.stringify(recent));
    } catch { /* The shortcuts still work within this tab. */ }
    shortcuts();
  }
  $("forget-queries").onclick = () => remember([]);

  function sourceData(data) {
    $("source-data").hidden = !data;
    $("inspection").textContent = data ? JSON.stringify(data, null, 2) : "";
  }
  function row(number, title, subtitle, metric) {
    const button = document.createElement("button");
    button.dataset.index = number;
    const name = document.createElement("strong"), info = document.createElement("span");
    const value = document.createElement("b");
    name.textContent = title;
    info.textContent = subtitle;
    value.textContent = metric;
    button.append(name, info, value);
    button.onclick = () => choose(number);
    return button;
  }
  function markSelection() {
    for (const button of results.children) {
      button.setAttribute("aria-current", String(Number(button.dataset.index) === selected?.index));
    }
  }
  function cellLabel(cell) {
    return [cell.kind || cell.class || "Neuron", cell.side, cell.transmitter].filter(Boolean).join(" · ");
  }
  function showRows(list, buttons) {
    buttons.forEach((button, i) => { button.tabIndex = i === 0 ? 0 : -1; });
    list.hidden = !buttons.length;
    list.replaceChildren(...buttons);
    list.scrollTop = 0;
  }
  function renderMatches() {
    const terms = filter.value.trim().toLowerCase().split(/\s+/);
    const visible = matches.filter(({ cell, index }) => {
      const fields = [cell.kind, cell.class, cell.side, cell.transmitter, cell.id, index].join(" ").toLowerCase();
      return terms.every(term => fields.includes(term));
    });
    const summary = matches.length === 32 ? "the first 32 matches" : `${matches.length} match${matches.length === 1 ? "" : "es"}`;
    $("cell-count").textContent = matches.length
      ? `Showing ${visible.length} of ${summary} for “${search}”.${visible.length ? "" : " Clear the filter to see all results."}`
      : `No matches for “${search}”. Try part of a type or a full ID.`;
    $("refine").hidden = matches.length < 2;
    $("back-to-results").hidden = !visible.length;
    showRows(results, visible.map(({ cell, index, spikes }) => row(index,
      cellLabel(cell), `#${index} · ${cell.id}`, `${spikes} spike${spikes === 1 ? "" : "s"}`)));
    markSelection();
  }
  filter.oninput = renderMatches;
  $("cell-search").onsubmit = async event => {
    event.preventDefault();
    const term = query.value.trim();
    if ($("find").disabled || !term) return;
    const id = ++request;
    $("refine").hidden = $("back-to-results").hidden = results.hidden = true;
    $("cell-count").textContent = "Searching…";
    try {
      const next = await find(term);
      if (id !== request) return;
      matches = next;
      search = term;
      filter.value = "";
      renderMatches();
      sourceData(matches);
      if (matches.length) remember([term, ...recent.filter(q => q !== term)].slice(0, 3));
    } catch (error) {
      if (id === request) $("cell-count").textContent = error.message;
    }
  };

  function renderEdges(direction) {
    const incoming = direction === "incoming";
    for (const key of ["incoming", "outgoing"]) {
      $(key).textContent = `${key === "incoming" ? "Incoming" : "Outgoing"} · ${selected[key].toLocaleString()}`;
      $(key).setAttribute("aria-pressed", String(key === direction));
    }
    const links = selected.edges.filter(edge => incoming
      ? edge.target === selected.index && edge.source !== selected.index
      : edge.source === selected.index);
    const omitted = selected.omitted_missing_somas;
    const summary = links.length
      ? `Strongest ${links.length} of ${selected[direction].toLocaleString()} ${direction} links.`
      : `No mapped ${direction} links.`;
    $("edge-count").textContent = !selected.cell.position ? "This neuron has no mapped position."
      : summary + (omitted ? ` Missing coordinates for ${omitted} links across both directions.` : "");
    showRows(edges, links.map(link => {
      const neighbor = incoming ? link.source : link.target;
      return row(neighbor, `Neuron #${neighbor}`, `${link.weight_mv.toPrecision(3)} mV`,
        `${link.contacts.toLocaleString()} contact${link.contacts === 1 ? "" : "s"}`);
    }));
  }
  $("incoming").onclick = () => renderEdges("incoming");
  $("outgoing").onclick = () => renderEdges("outgoing");

  function inspect(data) {
    const changed = data?.index !== selected?.index;
    if (!data) history.length = 0;
    else if (changed && selected) {
      if (history.at(-1) === data.index) history.pop();
      else history.push(selected.index);
      if (history.length > 32) history.shift();
    }
    selected = data;
    $("previous-cell").hidden = !history.length;
    $("cell-details").hidden = !data;
    $("neuron-message").textContent = data ? "" : "Select a search result or tap a neuron in the 3D view.";
    markSelection();
    sourceData(data || (search ? matches : null));
    index.value = data?.index ?? "";
    if (!data) return;
    const cell = data.cell;
    $("cell-name").textContent = cellLabel(cell);
    $("cell-metadata").textContent = `#${data.index} · ${cell.id}`;
    $("show-brain").disabled = !cell.position;
    const outgoing = changed ? !data.incoming && data.outgoing : $("outgoing").getAttribute("aria-pressed") === "true";
    renderEdges(outgoing ? "outgoing" : "incoming");
  }
  async function choose(number) {
    if ($("inspect").disabled) return;
    $("neuron-message").textContent = `Loading neuron #${number}…`;
    try {
      await select(number);
      if (selected?.index !== number) return;
      if (document.defaultView.matchMedia("(max-width: 1000px)").matches || !results.contains(document.activeElement)) {
        $("neighborhood-title").focus({ preventScroll: true });
        $("neighborhood").scrollIntoView({ block: "start" });
      }
    } catch (error) {
      $("neuron-message").textContent = error.message;
    }
  }
  $("inspect-index").onsubmit = event => { event.preventDefault(); choose(index.valueAsNumber); };
  $("previous-cell").onclick = () => choose(history.at(-1));
  $("show-brain").onclick = () => {
    $("brain").focus({ preventScroll: true });
    $("brain-panel").scrollIntoView({ block: "start" });
  };
  $("back-to-results").onclick = () => {
    (results.querySelector('[aria-current="true"]') || results.querySelector('[tabindex="0"]'))?.focus();
  };
  function focusSearch() {
    $("neurons").scrollIntoView({ block: "start" });
    query.focus({ preventScroll: true });
    query.select();
  }
  $("open-neurons").onclick = focusSearch;
  document.addEventListener("keydown", event => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.isComposing) return;
    if (event.key === "/" && !event.target.closest("input,textarea,select,[contenteditable]")) {
      event.preventDefault();
      focusSearch();
    }
  });
  for (const list of [results, edges]) {
    // One tab stop per list, with direct access to the first and last rows.
    list.addEventListener("focusin", event => {
      const previous = list.querySelector('[tabindex="0"]');
      if (previous) previous.tabIndex = -1;
      event.target.tabIndex = 0;
    });
    list.onkeydown = event => {
      const targets = {
        ArrowUp: event.target.previousElementSibling, ArrowDown: event.target.nextElementSibling,
        Home: list.firstElementChild, End: list.lastElementChild,
      };
      if (Object.hasOwn(targets, event.key)) {
        event.preventDefault();
        targets[event.key]?.focus();
      }
    };
  }
  function reset(count = 0) {
    request++;
    search = filter.value = "";
    matches = [];
    results.replaceChildren();
    $("refine").hidden = $("back-to-results").hidden = results.hidden = true;
    $("find").disabled = $("inspect").disabled = !count;
    index.max = Math.max(0, count - 1);
    $("cell-count").textContent = count ? `Search ${count.toLocaleString()} neurons.` : "Waiting for the connectome.";
    inspect(null);
    shortcuts();
  }
  return { inspect, reset };
}
