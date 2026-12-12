export const interactionLabels = { battle: 'Battle', trade: 'Trade', time_capsule: 'Time Capsule' };

const symbols = {
  battle: '<path d="M14 2 4 14h7l-1 8 10-13h-7z"/>',
  trade: '<path d="M3 8h17l-5-5M21 16H4l5 5"/>',
  time_capsule: '<path d="M5 3h14M5 21h14M7 3v5l10 8v5M17 3v5L7 16v5"/>',
};

// The server owns listings and consent. Only put a trainer on the board after
// receiving a snapshot, including after a reconnect or an expired invitation.
export function mountLinkClub({ document, panel, send, invite, whisper, selfUserId }) {
  const club = panel.querySelector('#community-club');
  const tab = panel.querySelector('[data-tab="club"]');
  club.innerHTML = `<div class="club-offer">
    <div class="club-intro">
      <svg width="80" height="44" viewBox="0 0 40 22" shape-rendering="crispEdges" aria-hidden="true">
        <path fill="#83ebcd" d="M5 6h2V3h26v3h2V1H5z"/>
        <path fill="#ffdc92" d="M19 5h2v3h2v2h-2v3h-2v-3h-2V8h2z"/>
        <path fill="#76efd0" d="M1 5h11v14h-2v2H1z"/><path fill="#b9aeff" d="M28 5h11v14h-2v2h-9z"/>
        <path fill="#101f36" d="M3 7h7v6H3zm27 0h7v6h-7zM4 15h1v1h1v1H5v1H4v-1H3v-1h1zm27 0h1v1h1v1h-1v1h-1v-1h-1v-1h1zM8 16h2v2H8zm27 0h2v2h-2z"/>
        <path fill="#ecfff6" d="M4 8h5v1H5v2H4zm27 0h5v1h-4v2h-1z"/>
      </svg>
      <div><strong>Play across maps</strong><p>Choose a mode to list yourself for 5 minutes. You decide which invites to accept.</p></div>
    </div>
    <div class="club-modes"></div>
    <div class="club-live" hidden><strong></strong><button type="button" data-action="withdraw">Withdraw</button></div>
    <p class="club-error" role="alert" hidden></p>
  </div>
  <div class="club-heading"><strong role="status">Available trainers</strong><button type="button" data-action="refresh">Refresh</button></div>
  <div class="club-list"></div>
  <footer hidden><button type="button" data-page="previous">‹ Previous</button><span></span><button type="button" data-page="next">Next ›</button></footer>`;
  const modes = club.querySelector('.club-modes');
  const live = club.querySelector('.club-live');
  const error = club.querySelector('.club-error');
  const list = club.querySelector('.club-list');
  const count = club.querySelector('.club-heading strong');
  const refresh = club.querySelector('[data-action=refresh]');
  const footer = club.querySelector('footer');
  const previous = footer.querySelector('[data-page=previous]');
  const next = footer.querySelector('[data-page=next]');
  const withdraw = live.querySelector('button');
  let offset = 0, online = false, busy = false, pendingOffer = null;
  let signature = '';
  const symbol = kind => `<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" aria-hidden="true">${symbols[kind]}</svg>`;
  const showError = message => {
    error.hidden = !message;
    error.textContent = message;
  };
  const updateButtons = () => {
    for (const control of club.querySelectorAll('[data-offer], [data-action=invite]')) {
      control.disabled = !online || busy || !!pendingOffer;
    }
    withdraw.disabled = !online || !!pendingOffer;
    refresh.disabled = !online;
  };
  const request = (page = offset) => {
    if (!online) return;
    try {
      send({ type: 'link_list', offset: page });
      offset = page;
    } catch (err) { showError(String(err.message ?? err)); }
  };
  const publish = kind => {
    try {
      send({ type: 'link_offer', kind });
      showError('');
      pendingOffer = { kind, sentAt: Date.now() };
      offset = 0;
      updateButtons();
      tab.focus();
    } catch (err) { showError(String(err.message ?? err)); }
  };
  for (const [kind, label] of Object.entries(interactionLabels)) {
    const button = document.createElement('button');
    button.type = 'button';
    button.dataset.offer = kind;
    button.dataset.kind = kind;
    button.innerHTML = symbol(kind);
    button.append(label);
    button.onclick = () => publish(kind);
    modes.append(button);
  }
  withdraw.onclick = () => publish(null);
  previous.onclick = () => request(Math.max(0, offset - 100));
  next.onclick = () => request(offset + 100);
  refresh.onclick = () => { showError(''); request(); };

  const row = ({ user_id: id, display_name: name, kind }) => {
    const item = document.createElement('div');
    item.className = 'club-trainer';
    item.dataset.kind = kind;
    item.dataset.userId = id;
    item.innerHTML = `<button type="button" data-action="message">${symbol(kind)}<span><strong></strong><small></small></span></button>
      <button type="button" data-action="invite">Invite</button>`;
    item.querySelector('strong').textContent = name;
    item.querySelector('small').textContent = interactionLabels[kind];
    const message = item.querySelector('[data-action=message]');
    message.title = `Whisper to ${name}`;
    message.onclick = () => whisper(id, name);
    const challenge = item.querySelector('[data-action=invite]');
    challenge.setAttribute('aria-label', `Invite ${name} · ${interactionLabels[kind]}`);
    challenge.onclick = () => { showError(''); invite(id, name, kind); };
    return item;
  };
  const empty = text => {
    const note = document.createElement('p');
    note.className = 'community-empty';
    note.textContent = text;
    list.replaceChildren(note);
  };
  const reset = connected => {
    online = connected;
    offset = 0;
    pendingOffer = null;
    signature = '';
    tab.classList.remove('listed');
    footer.hidden = live.hidden = true;
    modes.hidden = false;
    showError('');
    count.textContent = 'Available trainers';
    empty(online ? 'Looking for trainers…' : 'Reconnecting…');
    updateButtons();
  };
  reset(false);
  return {
    reset, request,
    setBusy(value) {
      if (busy === value) return;
      busy = value;
      updateButtons();
    },
    showError,
    failure(message) {
      pendingOffer = null;
      showError(message);
      updateButtons();
    },
    render({ own, offers, total, offset: page }) {
      if (page !== Math.min(offset, Math.floor(Math.max(0, total - 1) / 100) * 100)) return;
      // An earlier refresh can arrive before the post/withdraw response. If a
      // busy chat dropped that response, let the next regular poll reconcile.
      if (pendingOffer && own !== pendingOffer.kind && Date.now() - pendingOffer.sentAt < 5000) return;
      offset = page;
      pendingOffer = null;
      const snapshot = JSON.stringify([own, offers, total, page]);
      if (snapshot === signature) { updateButtons(); return; }
      signature = snapshot;
      tab.classList.toggle('listed', !!own);
      modes.hidden = !!own;
      live.hidden = !own;
      live.querySelector('strong').textContent = own ? `Listed · ${interactionLabels[own]}` : '';
      count.textContent = `Available trainers · ${total}`;
      footer.hidden = total <= 100;
      previous.disabled = offset === 0;
      next.disabled = offset + 100 >= total;
      footer.querySelector('span').textContent = `${offset + 1}–${Math.min(offset + 100, total)} of ${total}`;
      const focused = document.activeElement;
      const player = focused.closest('.club-trainer')?.dataset.userId;
      const top = list.scrollTop;
      const trainers = offers.filter(t => t.user_id !== selfUserId && Object.hasOwn(symbols, t.kind));
      if (trainers.length) list.replaceChildren(...trainers.map(row));
      else empty(own ? 'Keep exploring. Invitations will appear even with chat closed.' : 'No one listed yet. Pick a mode above to go first.');
      updateButtons();
      if (player) {
        const target = [...list.children].find(item => item.dataset.userId === player);
        (target?.querySelector(`[data-action="${focused.dataset.action}"]`) ?? tab).focus({ preventScroll: true });
      }
      list.scrollTop = top;
    },
  };
}
