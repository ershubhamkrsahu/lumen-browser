import type { BrowserCommand } from './types';

/** Preserve typed input for the native address normalizer and policy checks. */
export function addressSubmission(value: string): BrowserCommand | null {
  const input = value.trim();
  return input ? { type: 'navigate', url: input } : null;
}

export const DEFAULT_SEARCH_PROVIDER = 'https://duckduckgo.com/?q={query}';

export function looksLikeSearchQuery(value: string): boolean {
  const input = value.trim();
  if (!input) return false;
  if (/^(https?|file):\/\//i.test(input) || input.includes('://') || /^(javascript|data):/i.test(input)) {
    return false;
  }
  return /\s/.test(input) || !(input === 'localhost' || input.startsWith('localhost:') || input.includes('.'));
}

/** Standalone shell equivalent of the native normalizer for Codux/mock use. */
export function normalizeMockAddress(value: string, searchProvider = DEFAULT_SEARCH_PROVIDER): string | null {
  const input = value.trim();
  if (!input) return null;
  if (/^https?:\/\//i.test(input) || /^file:\/\//i.test(input)) return input;
  if (input.includes('://') || /^(javascript|data):/i.test(input)) return null;
  if (!/\s/.test(input) && (input === 'localhost' || input.startsWith('localhost:') || input.includes('.'))) {
    return `https://${input}`;
  }
  const template = searchProvider.includes('{query}') ? searchProvider : DEFAULT_SEARCH_PROVIDER;
  return template.replace('{query}', encodeURIComponent(input).replace(/%20/g, '+'));
}
