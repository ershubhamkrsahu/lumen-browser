import type { BrowserBridge, BrowserCommand, BrowserState } from './types';
import { MockBridge } from './mockBridge';

type NativeMessage = { kind: 'state'; state: BrowserState };

export class RustBridge implements BrowserBridge {
  private listeners = new Set<(state: BrowserState) => void>();
  private state?: BrowserState;
  constructor() {
    window.addEventListener('lumen-state', (event) => {
      const message = (event as CustomEvent<NativeMessage>).detail;
      if (message.kind === 'state') { this.state = message.state; this.listeners.forEach((listener) => listener(message.state)); }
    });
  }
  async getState() { this.post({ type: 'getState' }); while (!this.state) await new Promise((resolve) => window.setTimeout(resolve, 10)); return this.state; }
  async dispatch(command: BrowserCommand) { this.post(command); }
  subscribe(listener: (state: BrowserState) => void) { this.listeners.add(listener); return () => this.listeners.delete(listener); }
  private post(command: BrowserCommand | { type: 'getState' }) {
    const ipc = (window as Window & { ipc?: { postMessage(message: string): void } }).ipc;
    if (!ipc) throw new Error('Lumen native IPC is unavailable');
    ipc.postMessage(JSON.stringify({ kind: 'browser-command', command }));
  }
}

export const createBridge = (): BrowserBridge => window.location.protocol === 'lumen-shell:' ? new RustBridge() : new MockBridge();
