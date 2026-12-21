const dark = '#1b1f3b';
const light = '#ffffff';
/** WCAG AA for small text. */
const enough = 4.5;

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16) / 255);
  const [r, g, b] = channels.map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(first: string, second: string): number {
  const [high, low] = [luminance(first), luminance(second)].sort((a, b) => b - a);
  return (high + 0.05) / (low + 0.05);
}

/** The text colour chosen in Gmail, or dark or light text where that one is hard to read. */
export function readableText(background: string, text: string | null): string {
  if (text && contrast(background, text) >= enough) {
    return text;
  }
  return contrast(background, dark) >= contrast(background, light) ? dark : light;
}
