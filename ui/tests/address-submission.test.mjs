import { describe, expect, test } from 'bun:test';
import { addressSubmission, looksLikeSearchQuery, normalizeMockAddress } from '../src/addressSubmission.ts';

describe('address entry submission', () => {
  test('preserves typed input for the native URL/search and scheme policy', () => {
    expect(addressSubmission(' https://example.com/path ')).toEqual({ type: 'navigate', url: 'https://example.com/path' });
    expect(addressSubmission('docs.rs')).toEqual({ type: 'navigate', url: 'docs.rs' });
    expect(addressSubmission('Rust ownership')).toEqual({ type: 'navigate', url: 'Rust ownership' });
    expect(addressSubmission('javascript:alert(1)')).toEqual({ type: 'navigate', url: 'javascript:alert(1)' });
    expect(addressSubmission('   ')).toBeNull();
  });

  test('mock mode follows the same address, domain, search, and unsupported-scheme rules', () => {
    expect(normalizeMockAddress('docs.rs')).toBe('https://docs.rs');
    expect(normalizeMockAddress('Rust ownership')).toBe('https://duckduckgo.com/?q=Rust+ownership');
    expect(normalizeMockAddress('Rust ownership', 'https://www.google.com/search?q={query}')).toBe('https://www.google.com/search?q=Rust+ownership');
    expect(looksLikeSearchQuery('Rust ownership')).toBe(true);
    expect(looksLikeSearchQuery('docs.rs')).toBe(false);
    expect(normalizeMockAddress('javascript:alert(1)')).toBeNull();
  });
});
