import type { CSSProperties } from 'react';

function channel(value: number) {
  const normalized = value / 255;
  return normalized <= 0.03928 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4;
}

/** Pick readable foreground text for an arbitrary custom accent. */
export function contrastOn(accent: string): '#0B0C0E' | '#FFFFFF' {
  const match = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(accent);
  if (!match) return '#FFFFFF';
  const [, red, green, blue] = match;
  const luminance = 0.2126 * channel(Number.parseInt(red, 16))
    + 0.7152 * channel(Number.parseInt(green, 16))
    + 0.0722 * channel(Number.parseInt(blue, 16));
  return luminance > 0.179 ? '#0B0C0E' : '#FFFFFF';
}

export function accentStyle(accent: string): CSSProperties {
  return { '--accent': accent, '--accent-contrast': contrastOn(accent) } as CSSProperties;
}
