import { loadKeyBindings, keyLabel } from './player-customization.js?v=7';
import { interactionLabels, mountLinkClub } from './link-club.js?v=1';
import { mountWhispers } from './whisper.js?v=1';

const aliases = { s: 'say', say: 'say', '1': 'general', general: 'general', '2': 'trade', trade: 'trade', '3': 'lfg', lfg: 'lfg' };

export const channelLabels = { say: 'Say', general: '1. General', trade: '2. Trade', lfg: '3. Looking for Group', whisper: 'Whisper' };

export function channelName(value) {
  const name = value.toLowerCase();
  if (aliases[name]) return aliases[name];
  const custom = name.replace(/^custom:/, '');
  if (!/^[a-z0-9-]{1,24}$/.test(custom)) throw new Error('Channel names use 1–24 letters, digits or hyphens.');
  return `custom:${custom}`;
}

export function parseChat(input, selected = 'say', replyTarget = null) {
  let text = input.trim();
  let channel = selected;
  let target = null;
  if (text.startsWith('/')) {
    const match = /^\/(\S+)(?:\s+([\s\S]*))?$/.exec(text);
    if (!match) throw new Error('Enter a chat command or message.');
    const command = match[1].toLowerCase();
    text = (match[2] ?? '').trim();
    if (command === 'cancel') return { type: 'interaction_cancel' };
    if (command === 'battle' || command === 'tradewith' || command === 'timecapsule') {
      if (!text || /\s/.test(text)) throw new Error(`Use /${command} trainer-ID, or click a trainer’s name.`);
      return { type: 'interaction_request', target_user_id: text, kind: command === 'battle' ? 'battle' : command === 'timecapsule' ? 'time_capsule' : 'trade' };
    }
    if (command === 'help') return { help: true };
    if (command === 'join' || command === 'leave') {
      if (!text) throw new Error(`Use /${command} channel-name.`);
      return { type: command === 'join' ? 'chat_join' : 'chat_leave', channel: channelName(text) };
    }
    if (command === 'w' || command === 'whisper') {
      const whisper = /^(\S+)\s+([\s\S]+)$/.exec(text);
      if (!whisper) throw new Error('Use /w player-ID message. Click a trainer’s name to whisper.');
      target = whisper[1];
      text = whisper[2].trim();
      channel = 'whisper';
    } else if (command === 'r' || command === 'reply') {
      if (!replyTarget) throw new Error('No whisper to reply to yet.');
      target = replyTarget;
      channel = 'whisper';
    } else if (aliases[command]) {
      channel = aliases[command];
      if (!text) return { select: channel };
    } else {
      throw new Error('Unknown command. Use /help for chat commands.');
    }
  }
  if (!text || [...text].length > 280 || /[\u0000-\u001f\u007f-\u009f]/.test(text)) {
    throw new Error('Messages must contain 1–280 characters without control characters.');
  }
  return { type: 'chat', channel, target_user_id: target, text };
}

export function mountSpeechBubbles({ document, window, canvas, selfUserId }) {
  const layer = document.createElement('div');
  layer.id = 'speech-bubbles'; layer.setAttribute('aria-hidden', 'true');
  document.body.append(layer);
  const bubbles = new Map();
  return {
    update(state) {
      const now = window.Date.now();
      for (const event of state.events ?? []) {
        if (event.type !== 'chat' || event.channel !== 'say' || !event.text) continue;
        const id = event.from_user_id === selfUserId ? '__self__' : event.from_user_id;
        let bubble = bubbles.get(id);
        if (!bubble) {
          if (bubbles.size >= 24) { const oldest = bubbles.keys().next().value; bubbles.get(oldest).element.remove(); bubbles.delete(oldest); }
          const element = document.createElement('div'); element.className = 'speech-bubble';
          layer.append(element); bubble = { element }; bubbles.set(id, bubble);
        }
        bubble.element.textContent = event.text;
        bubble.expires = now + Math.min(10000, Math.max(5000, event.text.length * 45));
      }
      const rect = canvas.getBoundingClientRect();
      const heads = new Map((state.heads ?? []).map(head => [head.user_id, head]));
      for (const [id, bubble] of bubbles) {
        if (now >= bubble.expires) { bubble.element.remove(); bubbles.delete(id); continue; }
        const head = heads.get(id);
        bubble.element.hidden = !head || document.hidden || !!document.querySelector('dialog[open]');
        if (!head) continue;
        bubble.element.style.left = `${rect.left + head.x * rect.width}px`;
        bubble.element.style.top = `${rect.top + head.y * rect.height - 8}px`;
        bubble.element.classList.toggle('fading', bubble.expires - now < 700);
      }
    },
    clear() { for (const bubble of bubbles.values()) bubble.element.remove(); bubbles.clear(); },
    destroy() { layer.remove(); bubbles.clear(); },
  };
}

export function mountSocialChat(wasm, { document, window, playerId }) {
  const panel = document.createElement('section');
  panel.id = 'social-chat';
  panel.setAttribute('aria-label', 'Community');
  panel.innerHTML = `<button class="chat-toggle" type="button" aria-label="Open chat" title="Chat (Enter)" aria-expanded="false"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 11.5a7.5 7.5 0 0 1-7.5 7.5H5l-3 3V11.5A7.5 7.5 0 0 1 9.5 4h3a7.5 7.5 0 0 1 7.5 7.5Z"/></svg></button>
    <header class="chat-header" hidden><div><strong>Community</strong><span class="chat-status" role="status">Connecting…</span></div><button class="chat-nearby" type="button" aria-expanded="false">Nearby · 0</button><button class="chat-close" type="button" aria-label="Close chat" title="Return to game (Esc)" hidden>Close ×</button></header>
    <nav class="community-tabs" role="tablist" aria-label="Community" hidden>
      <button type="button" role="tab" data-tab="chat" aria-selected="true" aria-controls="community-chat">Chat</button>
      <button type="button" role="tab" data-tab="club" aria-selected="false" aria-controls="community-club" tabindex="-1">Link Club</button>
      <button type="button" role="tab" data-tab="social" aria-selected="false" aria-controls="community-social" tabindex="-1">Social</button>
      <button type="button" role="tab" data-tab="leaderboard" aria-selected="false" aria-controls="community-leaderboard" tabindex="-1">Leaderboard</button>
    </nav>
    <section id="community-club" role="tabpanel" aria-label="Link Club" hidden></section>
    <section id="community-social" role="tabpanel" aria-label="All users" hidden><div class="community-toolbar"><label class="sr-only" for="social-search">Search all users</label><input id="social-search" type="search" placeholder="Find a trainer…" maxlength="128"><span class="directory-count" aria-live="polite">All users</span></div><div class="directory-list"></div><footer class="directory-pages"><button type="button" data-page="previous">‹ Previous</button><span></span><button type="button" data-page="next">Next ›</button></footer></section>
    <section id="community-leaderboard" role="tabpanel" aria-label="Leaderboard" hidden><div class="community-toolbar"><label class="sr-only" for="leaderboard-metric">Rank by</label><select id="leaderboard-metric"><option value="pvp_wins">PvP · Battles won</option><option value="pvp_battles">PvP · Battles played</option><option value="pve_wins">PvE · Battles won</option><option value="pve_battles">PvE · Battles played</option><option value="trades">Completed player trades</option><option value="party_level">Highest combined party level</option></select></div><div class="leaderboard-list"></div><footer class="leaderboard-pages"><button type="button" data-page="previous">‹ Previous</button><span></span><button type="button" data-page="next">Next ›</button></footer><p class="leaderboard-note">Completed PvP and trades confirmed by both players. PvE totals come from game saves.</p></section>
    <div id="community-chat" class="chat-log" role="log" aria-label="Chat messages" aria-live="polite" aria-relevant="additions"></div>
    <div class="chat-welcome"><strong>Looking for a battle or trade?</strong><button type="button" data-action="open-club">Find a partner in Link Club ›</button></div>
    <button type="button" class="chat-latest" hidden>Latest ↓</button>
    <div class="chat-requests" aria-live="polite" aria-relevant="additions removals"></div><div class="chat-actions" hidden></div><div class="chat-players" hidden></div>
    <form hidden><label class="sr-only" for="chat-channel">Channel</label><select id="chat-channel"></select><label class="sr-only" for="chat-message">Message</label><input id="chat-message" autocomplete="off" placeholder="Say something…" enterkeyhint="send" maxlength="600"><button type="submit" aria-label="Send message">Send</button></form>`;
  document.body.append(panel);
  const log = panel.querySelector('.chat-log');
  const latest = panel.querySelector('.chat-latest');
  const input = panel.querySelector('#chat-message');
  const select = panel.querySelector('#chat-channel');
  const form = panel.querySelector('form');
  const toggle = panel.querySelector('.chat-toggle');
  const close = panel.querySelector('.chat-close');
  const header = panel.querySelector('.chat-header');
  const nearby = panel.querySelector('.chat-nearby');
  let rosterOpen = false;
  let activeTab = 'chat';
  const tabs = panel.querySelector('.community-tabs');
  const clubPanel = panel.querySelector('#community-club');
  const socialPanel = panel.querySelector('#community-social');
  const boardPanel = panel.querySelector('#community-leaderboard');
  const search = panel.querySelector('#social-search');
  const metric = panel.querySelector('#leaderboard-metric');
  let directory = [], directoryTotal = 0, directoryOffset = 0, directoryQuery = '';
  let rankings = [], rankingTotal = 0, rankingOffset = 0;
  let lastCommunityRequest = 0, searchTimer = null;
  let directoryLoaded = false, rankingsLoaded = false;
  const status = panel.querySelector('.chat-status');
  const actions = panel.querySelector('.chat-actions');
  const roster = panel.querySelector('.chat-players');
  const requests = panel.querySelector('.chat-requests');
  const controller = new window.AbortController();
  const listen = (target, event, handler, options = {}) => target.addEventListener(event, handler, { ...options, signal: controller.signal });
  const updateViewport = () => {
    const viewport = window.visualViewport;
    const height = viewport?.height ?? window.innerHeight;
    const top = viewport?.offsetTop ?? 0;
    panel.classList.toggle('compact', height < 300);
    panel.style.setProperty('--chat-viewport-height', height + 'px');
    panel.style.setProperty('--chat-viewport-bottom', Math.max(0, window.innerHeight - height - top) + 'px');
  };
  listen(window, 'resize', updateViewport);
  if (window.visualViewport) {
    listen(window.visualViewport, 'resize', updateViewport);
    listen(window.visualViewport, 'scroll', updateViewport);
  }
  updateViewport();
  let channels = ['general', 'trade', 'lfg'];
  let players = [];
  let selectedPlayer = null;
  let replyTarget = null;
  let connected = false;
  let open = false;
  let readingHistory = false;
  let newMessages = 0;
  let windowFocused = true;
  const selfUserId = `player-${playerId}`;
  const whispers = mountWhispers({ document, panel, selfUserId, input, select, toggle });
  const readingChat = () => open && activeTab === 'chat' && !readingHistory && !document.hidden && windowFocused;
  const showLatest = () => {
    readingHistory = false;
    newMessages = 0;
    latest.hidden = true;
    log.scrollTop = log.scrollHeight;
    if (readingChat()) whispers.markRead();
  };
  const refreshLatest = () => {
    latest.hidden = !open || activeTab !== 'chat' || !readingHistory;
    latest.textContent = newMessages ? `${newMessages} new ↓` : 'Latest ↓';
  };
  listen(log, 'scroll', () => {
    if (!open || activeTab !== 'chat') return;
    readingHistory = log.scrollHeight - log.scrollTop - log.clientHeight > 32;
    if (!readingHistory) newMessages = 0;
    if (readingChat()) whispers.markRead();
    refreshLatest();
  });
  listen(latest, 'click', () => { showLatest(); input.focus(); });
  let rosterSignature = '';
  const requestCards = new Map();
  let outgoingRequest = null;
  const swallowed = new Set();
  const speech = mountSpeechBubbles({ document, window, canvas: document.querySelector('canvas'), selfUserId });
  listen(window, 'pagehide', () => speech.clear());
  const help = '/s say · /1 general · /2 trade · /3 LFG · /w trainer-ID message · /r reply · /battle trainer-ID · /tradewith trainer-ID · /timecapsule trainer-ID · /cancel · /join name · /leave name';
  const updateChannels = () => {
    const previous = select.value;
    select.replaceChildren();
    for (const name of ['say', ...channels]) {
      const option = document.createElement('option');
      option.value = name;
      option.textContent = channelLabels[name] ?? name.replace(/^custom:/, '');
      select.append(option);
    }
    select.value = ['say', ...channels].includes(previous) ? previous : 'say';
  };
  updateChannels();
  const setOpen = (value, focusTab = false) => {
    open = value;
    panel.classList.toggle('editing', open);
    document.body.classList.toggle('chat-open', open);
    updateViewport();
    form.hidden = !open || activeTab !== 'chat';
    tabs.hidden = !open;
    clubPanel.hidden = !open || activeTab !== 'club';
    socialPanel.hidden = !open || activeTab !== 'social';
    boardPanel.hidden = !open || activeTab !== 'leaderboard';
    log.hidden = open && activeTab !== 'chat';
    nearby.hidden = activeTab !== 'chat';
    close.hidden = !open;
    header.hidden = !open;
    for (const control of log.querySelectorAll('button')) control.tabIndex = open ? 0 : -1;
    if (!open || (activeTab === 'chat' && !readingHistory)) showLatest();
    else refreshLatest();
    roster.hidden = !open || activeTab !== 'chat' || !rosterOpen;
    toggle.setAttribute('aria-expanded', String(open));
    whispers.refreshLabel();
    if (open) {
      const target = focusTab || activeTab === 'club' ? tabs.querySelector('[aria-selected=true]')
        : activeTab === 'social' ? search : activeTab === 'leaderboard' ? metric : input;
      target.focus();
      requestCommunity(true);
    }
    else { actions.hidden = true; document.querySelector('canvas')?.focus(); wasm.crystal_social_focus(false); }
  };
  const button = (label, action, handler) => {
    const el = document.createElement('button');
    el.type = 'button'; el.textContent = label; el.dataset.action = action;
    el.onclick = handler;
    return el;
  };
  const restoreRequestFocus = hadFocus => {
    if (!hadFocus) return;
    // WebKit need not emit focusout when a focused invitation is removed.
    // Return ownership explicitly without disturbing a draft or another control.
    const target = open ? activeTab === 'club' ? tabs.querySelector('[data-tab=club]')
      : activeTab === 'social' ? search : activeTab === 'leaderboard' ? metric : input
      : document.querySelector('canvas');
    target?.focus({ preventScroll: true });
    syncFocus();
  };
  const disableRequestActions = card => {
    const active = document.activeElement;
    // Safari pointer clicks can blur the game without focusing the button.
    const hadFocus = card.contains(active) || active === document.body || active === document.documentElement;
    for (const control of card.querySelectorAll('button')) control.disabled = true;
    // Disabling the active button can blur it before the reply removes its card.
    restoreRequestFocus(hadFocus);
  };
  const removeRequestCard = card => {
    const hadFocus = card?.contains(document.activeElement);
    card?.remove();
    restoreRequestFocus(hadFocus);
  };
  const clearOutgoingRequest = () => {
    removeRequestCard(outgoingRequest);
    outgoingRequest = null;
    club.setBusy(requestCards.size > 0);
  };
  const clearRequests = () => {
    const hadFocus = requests.contains(document.activeElement);
    requests.replaceChildren();
    requestCards.clear();
    outgoingRequest = null;
    club.setBusy(false);
    restoreRequestFocus(hadFocus);
  };
  const showOutgoingRequest = (kind, name) => {
    clearOutgoingRequest();
    const card = document.createElement('div');
    card.dataset.outgoing = 'true';
    card.append(`${interactionLabels[kind]} invitation to ${name} `);
    const cancel = button('Cancel', 'cancel', () => attempt(() => {
      send({ type: 'interaction_cancel' });
      disableRequestActions(card);
    }));
    card.append(cancel);
    outgoingRequest = card;
    requests.append(card);
    club.setBusy(true);
    actions.hidden = true;
  };
  const requestCommunity = (force = false) => {
    if (!open || activeTab === 'chat' || !connected) return;
    const now = window.Date.now();
    if (!force && now - lastCommunityRequest < 5000) return;
    lastCommunityRequest = now;
    if (activeTab === 'club') { club.request(); return; }
    attempt(() => send(activeTab === 'social'
      ? { type: 'social_list', query: directoryQuery, offset: directoryOffset }
      : { type: 'leaderboard', metric: metric.value, offset: rankingOffset }));
  };
  const setTab = (name, focus = true) => {
    activeTab = name;
    for (const tab of tabs.children) {
      tab.setAttribute('aria-selected', String(tab.dataset.tab === name));
      tab.tabIndex = tab.dataset.tab === name ? 0 : -1;
    }
    actions.hidden = true;
    setOpen(true, focus);
  };
  const renderCommunity = () => {
    const renderRows = (container, rows, loaded, board = false) => {
      const focusedId = container.contains(document.activeElement) ? document.activeElement.dataset.userId : null;
      const scrollTop = container.scrollTop;
      container.replaceChildren();
      if (!loaded || !rows.length) {
        const empty = document.createElement('p'); empty.className = 'community-empty';
        empty.textContent = !connected ? 'Reconnecting… Status will update when connected.' : !loaded ? 'Loading…' : board ? 'No scores yet. Be the first!' : directoryQuery ? 'No trainers match your search.' : 'No trainers yet.';
        container.append(empty); return;
      }
      for (const person of rows) {
        whispers.remember(person.user_id, person.display_name);
        const row = button('', 'community-player', () => showPlayer(person.user_id, person.display_name));
        row.className = 'community-player'; row.dataset.userId = person.user_id;
        row.disabled = person.user_id === selfUserId;
        if (board) {
          const rank = document.createElement('span'); rank.className = 'player-rank'; rank.textContent = '#' + person.rank;
          rank.dataset.rank = person.rank;
          row.append(rank);
        }
        if (person.user_id === selfUserId) row.classList.add('self');
        const dot = document.createElement('i'); dot.className = 'presence-dot'; dot.dataset.online = connected ? String(person.online) : 'unknown'; dot.setAttribute('aria-hidden', 'true');
        const name = document.createElement('span'); name.className = 'player-name'; name.textContent = person.display_name + (person.user_id === selfUserId ? ' (You)' : '');
        const presence = document.createElement('span'); presence.className = 'player-presence'; presence.textContent = !connected ? 'Unknown' : person.online ? 'Online' : 'Offline';
        row.append(dot, name, presence);
        if (board) { const score = document.createElement('strong'); score.className = 'player-score'; score.textContent = person.value.toLocaleString(); row.append(score); }
        container.append(row);
        if (person.user_id === focusedId) row.focus({ preventScroll: true });
      }
      container.scrollTop = scrollTop;
    };
    renderRows(panel.querySelector('.directory-list'), directory, directoryLoaded);
    renderRows(panel.querySelector('.leaderboard-list'), rankings, rankingsLoaded, true);
    if (selectedPlayer) {
      const selected = directory.find(p => p.user_id === selectedPlayer) ?? rankings.find(p => p.user_id === selectedPlayer);
      const online = connected && selected?.online !== false;
      for (const control of actions.querySelectorAll('button')) {
        control.disabled = !online || control.dataset.action !== 'whisper' && !players.some(p => p.user_id === selectedPlayer);
      }
    }
    panel.querySelector('.directory-count').textContent = `${directoryTotal} ${directoryQuery ? 'found' : 'users'}`;
    for (const [selector, offset, total, loaded] of [['.directory-pages', directoryOffset, directoryTotal, directoryLoaded], ['.leaderboard-pages', rankingOffset, rankingTotal, rankingsLoaded]]) {
      const footer = panel.querySelector(selector);
      footer.hidden = total <= 100;
      footer.querySelector('span').textContent = `${offset + 1}–${Math.min(offset + 100, total)} of ${total}`;
      footer.querySelector('[data-page="previous"]').disabled = !connected || !loaded || offset === 0;
      footer.querySelector('[data-page="next"]').disabled = !connected || !loaded || offset + 100 >= total;
    }
  };
  const append = (text, channel = 'system', user = null, name = null, direction = null) => {
    const line = document.createElement('div');
    line.className = `chat-line chat-${Object.hasOwn(channelLabels, channel) ? channel : 'system'}`;
    line.dataset.receivedAt = String(window.Date.now());
    if (user) {
      const sender = button(name, 'player', () => direction ? whisperTo(user, name) : showPlayer(user, name));
      sender.tabIndex = open ? 0 : -1;
      const label = document.createElement('span');
      label.className = 'channel-label';
      label.textContent = direction ?? channelLabels[channel] ?? channel.replace(/^custom:/, '');
      const time = document.createElement('time');
      const received = new window.Date(Number(line.dataset.receivedAt));
      time.dateTime = received.toISOString();
      time.textContent = received.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
      if (direction) line.append(label, ' ', sender, time, ' ');
      else line.append(sender, ' ', label, time, ' ');
    }
    const content = document.createElement('span');
    content.className = 'message-body';
    content.textContent = text;
    line.append(content);
    log.append(line);
    while (log.childElementCount > 200) log.firstElementChild.remove();
    if (readingHistory) { newMessages++; refreshLatest(); }
    else log.scrollTop = log.scrollHeight;
  };
  const send = message => {
    if (!connected) throw new Error('Reconnecting… Your draft is kept.');
    wasm.crystal_social_send(JSON.stringify(message));
  };
  const reportError = message => {
    append(message);
    if (open && activeTab === 'club') club.showError(message);
  };
  const attempt = fn => { try { fn(); } catch (error) { reportError(String(error.message ?? error)); } };
  const whisperTo = (id, name) => {
    setTab('chat', false);
    whispers.start(id, name);
  };
  const invitePlayer = (id, name, kind, type = 'interaction_request') => attempt(() => {
    if (outgoingRequest || requestCards.size) throw new Error('Respond to or cancel your current invitation first.');
    send({ type, target_user_id: id, kind });
    append(`${interactionLabels[kind]} request sent to ${name}.`);
    showOutgoingRequest(kind, name);
    if (activeTab === 'chat') input.focus();
    else tabs.querySelector('[aria-selected=true]').focus();
  });
  const club = mountLinkClub({
    document, panel, selfUserId, send, whisper: whisperTo,
    invite: (id, name, kind) => invitePlayer(id, name, kind, 'link_request'),
  });
  listen(panel.querySelector('[data-action=open-club]'), 'click', () => setTab('club'));
  const showPlayer = (id, name) => {
    selectedPlayer = id;
    setTab('chat', false);
    actions.replaceChildren();
    const title = document.createElement('span'); title.textContent = name;
    const person = directory.find(p => p.user_id === id) ?? rankings.find(p => p.user_id === id);
    const isNearby = players.some(p => p.user_id === id);
    const online = connected && (isNearby || person?.online === true || !person);
    const whisper = button('Whisper', 'whisper', () => whisperTo(id, name));
    whisper.disabled = !online; actions.append(title, whisper);
    for (const kind of isNearby && online ? ['battle', 'trade', 'time_capsule'] : []) {
      const invite = button(interactionLabels[kind], kind, () => invitePlayer(id, name, kind));
      invite.disabled = Boolean(outgoingRequest || requestCards.size);
      actions.append(invite);
    }
    if (!online) { const note = document.createElement('span'); note.textContent = 'Offline'; actions.append(note); }
    actions.hidden = false;
  };
  const submit = () => attempt(() => {
    if (!input.value.trim()) return;
    const message = parseChat(input.value, select.value, whispers.replyTo() ?? replyTarget);
    if (!input.value.trimStart().startsWith('/')) Object.assign(message, whispers.compose());
    if (message.help) append(help);
    else if (message.select) {
      if (!['say', ...channels].includes(message.select)) throw new Error('Join that channel first.');
      select.value = message.select;
    } else {
      if (message.type === 'interaction_request' && outgoingRequest) throw new Error('Cancel your current invitation first.');
      send(message);
      if (message.type === 'interaction_request') {
        append(`${interactionLabels[message.kind]} request sent.`);
        const name = players.find(player => player.user_id === message.target_user_id)?.display_name ?? message.target_user_id;
        showOutgoingRequest(message.kind, name);
      }
    }
    input.value = '';
    if (message.select && whispers.active()) whispers.start(null);
    else whispers.sent(message);
    showLatest();
  });
  for (const tab of tabs.children) listen(tab, 'click', () => setTab(tab.dataset.tab));
  listen(search, 'input', () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(() => { directoryQuery = search.value.trim(); directoryOffset = 0; directoryLoaded = false; renderCommunity(); requestCommunity(true); }, 250);
  });
  listen(metric, 'change', () => { rankingOffset = 0; rankingsLoaded = false; renderCommunity(); requestCommunity(true); });
  for (const [selector, kind] of [['.directory-pages', 'social'], ['.leaderboard-pages', 'leaderboard']]) {
    for (const control of panel.querySelectorAll(`${selector} button`)) listen(control, 'click', () => {
      const delta = control.dataset.page === 'next' ? 100 : -100;
      if (kind === 'social') { directoryOffset = Math.max(0, directoryOffset + delta); directoryLoaded = false; }
      else { rankingOffset = Math.max(0, rankingOffset + delta); rankingsLoaded = false; }
      renderCommunity();
      requestCommunity(true);
    });
  }
  listen(toggle, 'click', () => setOpen(!open));
  listen(close, 'click', () => setOpen(false));
  listen(nearby, 'click', () => {
    rosterOpen = !rosterOpen;
    roster.hidden = !rosterOpen;
    nearby.setAttribute('aria-expanded', String(rosterOpen));
  });
  listen(form, 'submit', event => { event.preventDefault(); submit(); });
  listen(input, 'input', () => whispers.bindReply(replyTarget));
  const captureKeys = event => {
    if (event.crystalGameControl) return;
    if (event.type === 'keydown' && event.repeat && swallowed.has(event.code || event.key)) {
      event.preventDefault(); event.stopImmediatePropagation(); return;
    }
    if (event.type === 'keyup' && swallowed.delete(event.code || event.key)) {
      event.preventDefault(); event.stopImmediatePropagation(); return;
    }
    if (panel.contains(document.activeElement)) {
      event.stopImmediatePropagation();
      if (event.type === 'keydown') {
        swallowed.add(event.code || event.key);
        if (document.activeElement?.dataset.tab && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) {
          event.preventDefault();
          const names = [...tabs.children].map(tab => tab.dataset.tab);
          const index = event.key === 'Home' ? 0 : event.key === 'End' ? names.length - 1
            : (names.indexOf(activeTab) + (event.key === 'ArrowRight' ? 1 : -1) + names.length) % names.length;
          setTab(names[index]);
        } else if (event.key === 'Escape') { event.preventDefault(); setOpen(false); }
        else if (event.key === 'Enter' && document.activeElement === input && !event.isComposing) {
          event.preventDefault(); if (!event.repeat) submit();
        }
      }
      return;
    }
    if (event.type !== 'keydown' || event.ctrlKey || event.metaKey || event.altKey || event.repeat ||
        document.querySelector('dialog[open]') || document.activeElement?.isContentEditable ||
        /^(INPUT|TEXTAREA|SELECT|BUTTON|A|SUMMARY)$/.test(document.activeElement?.tagName)) return;
    const bindings = loadKeyBindings(window);
    const code = event.code || (event.key.length === 1 ? `Key${event.key.toUpperCase()}` : event.key);
    if (code === bindings.chat || event.key === '/') {
      event.preventDefault(); event.stopImmediatePropagation(); swallowed.add(event.code || event.key);
      setTab('chat', false); if (event.key === '/' && !input.value) input.value = '/';
    } else if (code === bindings.start || code === bindings.select) {
      event.preventDefault(); event.stopImmediatePropagation(); swallowed.add(event.code);
      const canvas = document.querySelector('canvas');
      const isSelect = code === bindings.select;
      for (const type of ['keydown', 'keyup']) {
        const start = new window.KeyboardEvent(type, { key: isSelect ? 'Shift' : 'Enter', code: isSelect ? 'ShiftRight' : 'Enter', bubbles: true });
        Object.defineProperty(start, 'crystalGameControl', { value: true });
        // Give the game a frame to observe Start before releasing it.
        if (type === 'keydown') canvas?.dispatchEvent(start);
        else window.setTimeout(() => canvas?.dispatchEvent(start), 60);
      }
    } else if (event.key === 'Enter' || code === 'ShiftRight') {
      // Only configured physical bindings may forward the engine's internal
      // Start and Select keys. Touch/controller events bypass this physical-key path.
      event.preventDefault(); event.stopImmediatePropagation(); swallowed.add(event.code || event.key);
    }
  };
  const updateBindingLabels = () => {
    const bindings = loadKeyBindings(window);
    panel.querySelector('.chat-toggle').title = `Chat (${keyLabel(bindings.chat)})`;
    for (const element of document.querySelectorAll('[data-chat-key]')) element.textContent = keyLabel(bindings.chat);
    for (const element of document.querySelectorAll('[data-start-key]')) element.textContent = keyLabel(bindings.start);
    for (const element of document.querySelectorAll('[data-select-key]')) element.textContent = keyLabel(bindings.select);
    document.querySelector('canvas')?.setAttribute('aria-label', `Game screen. Arrow keys or WASD move; Z confirms; X goes back; ${keyLabel(bindings.start)} opens the game menu; ${keyLabel(bindings.chat)} opens chat; ${keyLabel(bindings.select)} is Select.`);
  };
  listen(window, 'geothite-key-bindings-changed', updateBindingLabels);
  listen(window, 'storage', updateBindingLabels);
  updateBindingLabels();
  listen(window, 'keydown', captureKeys, { capture: true });
  listen(window, 'keyup', captureKeys, { capture: true });
  const syncFocus = () => {
    if (readingChat()) whispers.markRead();
    wasm.crystal_social_focus(windowFocused && !document.hidden && panel.contains(document.activeElement));
  };
  listen(panel, 'focusin', syncFocus);
  listen(panel, 'focusout', () => queueMicrotask(syncFocus));
  listen(window, 'focus', () => { windowFocused = true; syncFocus(); });
  listen(window, 'blur', () => { windowFocused = false; swallowed.clear(); syncFocus(); });
  listen(document, 'visibilitychange', syncFocus);
  const poll = () => {
    for (const line of log.children) line.classList.toggle('chat-faded', window.Date.now() - Number(line.dataset.receivedAt) >= 10000);
    try {
      const state = JSON.parse(wasm.crystal_social_poll());
      speech.update(state);
      if (connected && !state.connected) { speech.clear(); clearRequests(); actions.hidden = true; }
      const connectionChanged = connected !== state.connected;
      connected = state.connected;
      if (connectionChanged) {
        lastCommunityRequest = 0;
        club.reset(connected);
        if (connected) { directoryLoaded = false; rankingsLoaded = false; }
        renderCommunity();
      }
      if (status.dataset.connected !== String(connected)) {
        status.textContent = connected ? 'Connected' : 'Reconnecting…';
        status.dataset.connected = String(connected);
      }
      players = connected ? state.players ?? [] : [];
      const signature = JSON.stringify(players);
      if (signature !== rosterSignature) {
        for (const player of players) whispers.remember(player.user_id, player.display_name);
        nearby.textContent = 'Nearby · ' + players.filter(p => p.user_id !== selfUserId).length;
        rosterSignature = signature;
        roster.replaceChildren(...players.filter(p => p.user_id !== selfUserId).map(p => button(p.display_name, 'player', () => showPlayer(p.user_id, p.display_name))));
        if (selectedPlayer && activeTab === 'chat' && !players.some(p => p.user_id === selectedPlayer)) { actions.hidden = true; selectedPlayer = null; }
      }
      if (state.selected_player) {
        const player = players.find(p => p.user_id === state.selected_player);
        if (player) showPlayer(player.user_id, player.display_name);
      }
      for (const event of state.events) {
        if (connected && event.type === 'link_board') {
          club.render(event);
        } else if (connected && event.type === 'social_users' && event.query === directoryQuery
          && event.offset === Math.min(directoryOffset, Math.floor(Math.max(0, event.total - 1) / 100) * 100)) {
          directory = event.users; directoryTotal = event.total; directoryOffset = event.offset; directoryLoaded = true; renderCommunity();
        } else if (connected && event.type === 'leaderboard' && event.metric === metric.value
          && event.offset === Math.min(rankingOffset, Math.floor(Math.max(0, event.total - 1) / 100) * 100)) {
          rankings = event.entries; rankingTotal = event.total; rankingOffset = event.offset; rankingsLoaded = true; renderCommunity();
        } else if (event.type === 'chat') {
          if (event.channel === 'whisper' && event.from_user_id !== selfUserId) replyTarget = event.from_user_id;
          whispers.observe(event, readingChat());
          const { user, name, label } = whispers.describe(event);
          append(event.text, event.channel, user, name, label);
        } else if (event.type === 'chat_channels') {
          channels = event.channels; updateChannels();
        } else if (connected && event.type === 'welcome') {
          for (const channel of channels.filter(name => !['general', 'trade', 'lfg'].includes(name))) send({ type: 'chat_join', channel });
          for (const channel of ['general', 'trade', 'lfg'].filter(name => !channels.includes(name))) send({ type: 'chat_leave', channel });
        } else if (event.type === 'error') {
          if (event.code === 'link_error') {
            club.failure(event.message);
            if (!open || activeTab !== 'club') append(event.message);
            continue;
          }
          reportError(event.message);
          for (const control of requests.querySelectorAll('button')) control.disabled = false;
          if (event.code === 'social_error' || event.code === 'invalid_request') { actions.hidden = true; clearOutgoingRequest(); }
        } else if (connected && event.type === 'interaction_request') {
          const card = document.createElement('div');
          card.append(`${event.from_display_name} · ${interactionLabels[event.kind]} `);
          for (const accepted of [true, false]) card.append(button(accepted ? 'Accept' : 'Decline', accepted ? 'accept' : 'decline', () => attempt(() => {
            send({ type: 'interaction_response', request_id: event.request_id, target_user_id: event.from_user_id, accepted });
            disableRequestActions(card);
          })));
          removeRequestCard(requestCards.get(event.request_id));
          requestCards.set(event.request_id, card); requests.append(card);
          club.setBusy(true);
        } else if (event.type === 'interaction_response') {
          clearOutgoingRequest();
          removeRequestCard(requestCards.get(event.request_id)); requestCards.delete(event.request_id);
          club.setBusy(requestCards.size > 0);
          actions.hidden = true;
          if (!event.accepted) { reportError('Request declined or cancelled.'); requestCommunity(true); }
          else setOpen(false);
        } else if (event.type === 'match_found') {
          clearRequests(); club.reset(connected); setOpen(false);
        }
      }
      requestCommunity();
    } catch (error) {
      status.textContent = 'Chat unavailable'; status.dataset.connected = 'false'; connected = false;
      speech.clear(); clearRequests(); actions.hidden = true;
      club.reset(false);
      players = []; rosterSignature = ''; roster.replaceChildren(); nearby.textContent = 'Nearby · 0';
      renderCommunity();
    }
  };
  renderCommunity();
  const timer = window.setInterval(poll, 150);
  return () => { speech.destroy(); controller.abort(); document.body.classList.remove('chat-open'); window.clearInterval(timer); window.clearTimeout(searchTimer); wasm.crystal_social_focus(false); panel.remove(); };
}
