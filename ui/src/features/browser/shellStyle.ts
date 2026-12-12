import type { CSSProperties } from 'react';
import type { BrowserState } from '../../types';
import { accentStyle } from '../../ui';

export function shellClasses(state: BrowserState, base: string) {
  return `${base} theme-${state.theme} density-${state.density} text-size-${state.textSize ?? 'default'}${state.minimalChrome ? ' minimal-chrome' : ''}${state.highContrast ? ' high-contrast' : ''}${state.strongFocus ? ' strong-focus' : ''}${state.reduceMotion ? ' reduce-motion' : ''}`;
}

export function shellStyle(state: BrowserState): CSSProperties {
  const radius = state.cornerRadius ?? 10;
  return {
    ...accentStyle(state.accent),
    '--corner-tl': `${(state.cornerTopLeft ?? true) ? radius : 0}px`,
    '--corner-tr': `${(state.cornerTopRight ?? true) ? radius : 0}px`,
    '--corner-bl': `${(state.cornerBottomLeft ?? false) ? radius : 0}px`,
    '--corner-br': `${(state.cornerBottomRight ?? false) ? radius : 0}px`,
  } as CSSProperties;
}
