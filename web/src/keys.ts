/** Keys without a character, as getch() reports them: 256 + scan code */
const SPECIAL: Record<string, number> = {
  Enter: 13, Backspace: 8, Tab: 9, Escape: 27,
  Home: 327, ArrowUp: 328, PageUp: 329, ArrowLeft: 331, ArrowRight: 333, End: 335, ArrowDown: 336, PageDown: 337,
  Insert: 338, Delete: 339,
  F1: 315, F2: 316, F3: 317, F4: 318, F5: 319, F6: 320, F7: 321, F8: 322, F9: 323, F10: 324,
};

/** What the game gets for a key of the browser; undefined for keys it does not know */
export function gameKey(key: string): number | undefined {
  if (key.length !== 1) return SPECIAL[key];
  const code = key.charCodeAt(0);
  return code < 128 ? code : undefined;
}
