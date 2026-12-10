import type { BrowserCommand } from './types';

/** Preserve typed input for the native address normalizer and policy checks. */
export function addressSubmission(value: string): BrowserCommand | null {
  const input = value.trim();
  return input ? { type: 'navigate', url: input } : null;
}

/** Standalone shell equivalent of the native normalizer for Codux/mock use. */
export function normalizeMockAddress(value: string): string | null {
  const input = value.trim();
  if (!input) return null;
  if (/^https?:\/\//i.test(input) || /^file:\/\//i.test(input)) return input;
  if (input.includes('://') || /^(javascript|data):/i.test(input)) return null;
  if (!/\s/.test(input) && (input === 'localhost' || input.startsWith('localhost:') || input.includes('.'))) {
    return `https://${input}`;
  }
  return `https://duckduckgo.com/?q=${encodeURIComponent(input).replace(/%20/g, '+')}`;
}
