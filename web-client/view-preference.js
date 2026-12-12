// Keep the player's choice separate from automatic defaults in older clients.
export const modeKey = northstar => northstar ? 'crystal.display.mode.northstar.explicit' : 'crystal.display.mode';

export function savedRendererView(storage, northstar) {
  const saved = storage.getItem(modeKey(northstar));
  if (['2d', '3d', 'tui'].includes(saved)) return saved;
  if (northstar) {
    const previous = storage.getItem('crystal.display.mode.northstar');
    if (['2d', '3d', 'tui'].includes(previous)) return previous;
  }
  return null;
}
