// The composer keeps drafts in this tab only. A null recipient means public chat.
export function mountWhispers({ document, panel, selfUserId, input, select, toggle }) {
  const names = new Map();
  const drafts = new Map();
  const placeholder = input.placeholder;
  let recipient = null;
  let replyTo = null;
  let unread = 0;

  const chip = document.createElement('button');
  chip.type = 'button';
  chip.className = 'whisper-recipient';
  chip.dataset.action = 'end-whisper';
  chip.hidden = true;
  const address = document.createElement('span');
  address.className = 'whisper-name';
  const close = document.createElement('span');
  close.setAttribute('aria-hidden', 'true');
  close.textContent = '×';
  chip.append(address, close);
  select.after(chip);
  const updateAddress = () => {
    const name = names.get(recipient) ?? recipient;
    address.textContent = `To ${name}`;
    chip.title = `End whisper to ${name}`;
    chip.setAttribute('aria-label', chip.title);
    input.setAttribute('aria-label', `Whisper to ${name}`);
  };
  const remember = (id, name) => {
    if (!id || !name || names.get(id) === name) return;
    names.set(id, name);
    // Match the chat log's limit instead of retaining the whole server directory.
    if (names.size > 200) names.delete(names.keys().next().value);
    if (id === recipient) updateAddress();
  };
  const start = (id, name) => {
    remember(id, name);
    if (id !== recipient) {
      if (input.value) drafts.set(recipient, { text: input.value, replyTo });
      recipient = id;
      const draft = drafts.get(id);
      input.value = draft?.text ?? '';
      replyTo = draft?.replyTo ?? null;
      drafts.delete(id);
      select.hidden = id !== null;
      chip.hidden = id === null;
      input.placeholder = id === null ? placeholder : 'Private message…';
      if (id === null) input.removeAttribute('aria-label');
      else updateAddress();
    }
    input.focus();
  };
  chip.onclick = () => start(null);

  const tab = panel.querySelector('[data-tab="chat"]');
  const badges = [toggle, tab].map(control => {
    const badge = document.createElement('span');
    badge.className = 'whisper-unread';
    badge.hidden = true;
    badge.setAttribute('aria-hidden', 'true');
    control.append(badge);
    return badge;
  });
  const showUnread = count => {
    unread = count;
    for (const badge of badges) {
      badge.hidden = !count;
      badge.textContent = count > 99 ? '99+' : count ? String(count) : '';
    }
    const action = toggle.getAttribute('aria-expanded') === 'true' ? 'Close chat' : 'Open chat';
    const suffix = count ? `, ${count} unread whisper${count === 1 ? '' : 's'}` : '';
    toggle.setAttribute('aria-label', action + suffix);
    if (count) tab.setAttribute('aria-label', 'Chat' + suffix);
    else tab.removeAttribute('aria-label');
  };

  return {
    start,
    remember,
    active: () => recipient,
    // A second trainer whispering mid-sentence must never redirect a reply.
    bindReply(latest) {
      if (/^\s*\/(?:r|reply)\s/i.test(input.value)) replyTo ??= latest;
      else replyTo = null;
    },
    replyTo: () => replyTo,
    compose: () => ({ channel: recipient === null ? select.value : 'whisper', target_user_id: recipient }),
    sent(message) {
      replyTo = null;
      if (message.channel === 'whisper' && message.target_user_id) start(message.target_user_id);
    },
    observe(event, visible) {
      remember(event.from_user_id, event.from_display_name);
      if (!visible && event.channel === 'whisper' && event.from_user_id !== selfUserId) showUnread(unread + 1);
    },
    markRead() {
      if (unread) showUnread(0);
    },
    refreshLabel: () => showUnread(unread),
    describe(event) {
      const { from_user_id: user, from_display_name: name, target_user_id: target } = event;
      if (event.channel !== 'whisper') return { user, name, label: null };
      if (user !== selfUserId) return { user, name, label: 'Whisper from' };
      return { user: target, name: names.get(target) ?? target, label: 'Whisper to' };
    },
  };
}
