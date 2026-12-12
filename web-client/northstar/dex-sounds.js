// Inside Northstar these links target the shell's existing Sounds view.
// A directly opened Pokédex keeps its page and presents the same player locally.
if (window.self === window.top) {
  document.addEventListener('click', event => {
    const link = event.target.closest('.dex-effects');
    if (!link || event.defaultPrevented || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    document.querySelector('video')?.pause();
    const dialog = document.createElement('dialog');
    dialog.className = 'dex-player';
    dialog.setAttribute('aria-label', 'Sound Explorer');
    const frame = document.createElement('iframe');
    frame.title = 'Sound Explorer';
    frame.src = '/northstar/sounds/#effects';
    frame.dataset.sound = 'effects';
    frame.dataset.move = link.hash.split('/')[2] || '';
    frame.setAttribute('data-dex-effects', '');
    frame.addEventListener('load', () => {
      const doc = frame.contentDocument;
      doc.documentElement.dataset.companion = 'sounds';
      const theme = doc.createElement('link');
      theme.rel = 'stylesheet';
      theme.href = '/northstar/companion.css';
      doc.head.append(theme);
      doc.dispatchEvent(new Event('northstar-visibility'));
    });
    dialog.addEventListener('close', () => {
      dialog.remove();
      link.focus({ preventScroll: true });
    });
    dialog.append(frame);
    document.body.append(dialog);
    dialog.showModal();
  });
}
