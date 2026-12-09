/** Return true only for an active tab that has just lost active status. */
export function activeTabJustBecameInactive(wasActive: boolean, isActive: boolean): boolean {
  return wasActive && !isActive;
}
