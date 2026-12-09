import { describe, expect, test } from 'bun:test';
import { activeTabJustBecameInactive } from '../src/tabMenuState.ts';

describe('tab action menu lifecycle', () => {
  test('dismisses when keyboard or pointer activation switches away from its tab', () => {
    expect(activeTabJustBecameInactive(true, false)).toBe(true);
  });

  test('does not close a menu on an inactive tab or while its tab stays active', () => {
    expect(activeTabJustBecameInactive(false, false)).toBe(false);
    expect(activeTabJustBecameInactive(true, true)).toBe(false);
  });
});
