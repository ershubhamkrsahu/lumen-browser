import type { BrowserBridge, BrowserCommand, BrowserState } from './types';
import { normalizeMockAddress } from './addressSubmission';

const seed: BrowserState = {
  tabs: [
    { id: 'github', title: 'GitHub', host: 'github.com', url: 'https://github.com', workspaceId: 'research', pinned: true },
    { id: 'mail', title: 'Mail — Inbox', host: 'mail.example', url: 'https://mail.example/inbox', workspaceId: 'research', status: 'audio' },
    { id: 'docs', title: 'Rust ownership — Docs', host: 'docs.rs', url: 'https://docs.rs', workspaceId: 'research', active: true },
    { id: 'local', title: 'Localhost', host: 'localhost', url: 'http://localhost:3000', workspaceId: 'work', status: 'unread' },
    { id: 'notes', title: 'Research notes', host: 'notes.local', url: 'lumen://notes', workspaceId: 'work', status: 'sleeping', memoryMiB: 84 },
    { id: 'rust', title: 'The Rust Book', host: 'doc.rust-lang.org', url: 'https://doc.rust-lang.org/book', workspaceId: 'research' },
  ],
  workspaces: [{ id: 'research', name: 'Research', color: '#A65A3A' }, { id: 'work', name: 'Work', color: '#22C55E' }],
  activeWorkspaceId: 'research', canBack: true, canForward: false, isLoading: false, isPrivate: false,
  sidebarCollapsed: false, sidebarRevealed: false, sidebarCollapsedWidth: 36, layout: 'vertical', theme: 'dark', accent: '#A65A3A', sidebarSide: 'left', density: 'comfortable', textSize: 'default', searchProvider: 'https://duckduckgo.com/?q={query}', restoreTabs: true, homeWallpaper: '', homeFavoritesMode: 'hover', homeHistoryMode: 'hover', homeShowFavorites: true, homeShowHistory: true, customWallpapers: [], settingsOpen: false, minimalChrome: false,
  cornerRadius: 10, cornerTopLeft: true, cornerTopRight: true, cornerBottomLeft: false, cornerBottomRight: false,
  reduceMotion: false, highContrast: false,
  strongFocus: false,
  gestures: { left: 'none', right: 'none', up: 'none', down: 'none' },
  downloadsDirectory: '', askDownloadLocation: false, recentlyClosedCount: 2,
  keyboardShortcuts: { focusAddress: 'Ctrl+L', commandPalette: 'Ctrl+K', newTab: 'Ctrl+T', closeTab: 'Ctrl+W' },
  downloads: [{ id: '1', name: 'rust-book.pdf', progress: 0.72, bytes: '2.1 / 2.9 MB' }],
  engine: { trackerCount: 12, sandbox: true, memoryMiB: 261 },
};

export class MockBridge implements BrowserBridge {
  private state = structuredClone(seed);
  private listeners = new Set<(state: BrowserState) => void>();
  async getState() { return structuredClone(this.state); }
  subscribe(listener: (state: BrowserState) => void) { this.listeners.add(listener); return () => this.listeners.delete(listener); }
  async dispatch(command: BrowserCommand) {
    const active = this.state.tabs.find((tab) => tab.active);
    switch (command.type) {
      case 'activateTab': this.state.tabs = this.state.tabs.map((tab) => ({ ...tab, active: tab.id === command.id })); break;
      case 'closeTab': {
        if (this.state.tabs.length > 1) this.state.tabs = this.state.tabs.filter((tab) => tab.id !== command.id);
        if (!this.state.tabs.some((tab) => tab.active)) this.state.tabs[0].active = true;
        break;
      }
      case 'togglePinned': {
        const tab = this.state.tabs.find((candidate) => candidate.id === command.id);
        if (tab) tab.pinned = !tab.pinned;
        break;
      }
      case 'setTabGroup': {
        const tab = this.state.tabs.find((candidate) => candidate.id === command.id);
        if (tab) tab.group = command.name;
        break;
      }
      case 'createTab': {
        const id = `tab-${Date.now()}`; this.state.tabs = this.state.tabs.map((tab) => ({ ...tab, active: false }));
        this.state.tabs.push({ id, title: 'New tab', host: 'duckduckgo.com', url: command.url ?? 'https://duckduckgo.com', workspaceId: this.state.activeWorkspaceId, active: true }); break;
      }
      case 'navigate': if (active) { const url = normalizeMockAddress(command.url, this.state.searchProvider); if (url) { active.url = url; active.host = new URL(url).host || url; active.title = active.host; } } break;
      case 'reload': if (active) active.loading = true; window.setTimeout(() => { if (active) active.loading = false; this.emit(); }, 400); break;
      case 'back': this.state.canBack = false; break;
      case 'forward': this.state.canForward = true; break;
      case 'stop': this.state.isLoading = false; break;
      case 'setPreference': {
        const key = command.key as keyof BrowserState;
        if (key === 'theme') this.state.theme = command.value as BrowserState['theme'];
        else if (key === 'layout') this.state.layout = command.value as BrowserState['layout'];
        else if (key === 'accent') this.state.accent = String(command.value);
        else if (key === 'sidebarSide') this.state.sidebarSide = command.value as BrowserState['sidebarSide'];
        else if (key === 'density') this.state.density = command.value as BrowserState['density'];
        else if (key === 'textSize') this.state.textSize = command.value as BrowserState['textSize'];
        else if (key === 'reduceMotion') this.state.reduceMotion = Boolean(command.value);
        else if (key === 'highContrast') this.state.highContrast = Boolean(command.value);
        else if (key === 'strongFocus') this.state.strongFocus = Boolean(command.value);
        else if (key === 'downloadsDirectory') this.state.downloadsDirectory = String(command.value);
        else if (key === 'askDownloadLocation') this.state.askDownloadLocation = Boolean(command.value);
        else if (command.key === 'shortcutFocusAddress' && this.state.keyboardShortcuts) this.state.keyboardShortcuts.focusAddress = String(command.value);
        else if (command.key === 'shortcutCommandPalette' && this.state.keyboardShortcuts) this.state.keyboardShortcuts.commandPalette = String(command.value);
        else if (command.key === 'shortcutNewTab' && this.state.keyboardShortcuts) this.state.keyboardShortcuts.newTab = String(command.value);
        else if (command.key === 'shortcutCloseTab' && this.state.keyboardShortcuts) this.state.keyboardShortcuts.closeTab = String(command.value);
        else if (key.startsWith('gesture') && this.state.gestures) {
          const direction = key.slice('gesture'.length).toLowerCase() as keyof NonNullable<BrowserState['gestures']>;
          this.state.gestures[direction] = String(command.value);
        }
        else if (key === 'sidebarCollapsed') this.state.sidebarCollapsed = Boolean(command.value);
        else if (key === 'sidebarHover') this.state.sidebarHover = Boolean(command.value);
        else if (key === 'sidebarWidth') this.state.sidebarWidth = Number(command.value);
        else if (key === 'sidebarCollapsedWidth') this.state.sidebarCollapsedWidth = Number(command.value);
        else if (key === 'addressHover') this.state.addressHover = Boolean(command.value);
        else if (key === 'minimalChrome' || command.key === 'minimalLumen') this.state.minimalChrome = Boolean(command.value);
        else if (key === 'cornerRadius') this.state.cornerRadius = Number(command.value);
        else if (key === 'cornerTopLeft') this.state.cornerTopLeft = Boolean(command.value);
        else if (key === 'cornerTopRight') this.state.cornerTopRight = Boolean(command.value);
        else if (key === 'cornerBottomLeft') this.state.cornerBottomLeft = Boolean(command.value);
        else if (key === 'cornerBottomRight') this.state.cornerBottomRight = Boolean(command.value);
        else if (command.key === 'roundedCorners') {
          const enabled = Boolean(command.value);
          this.state.cornerTopLeft = enabled;
          this.state.cornerTopRight = enabled;
          this.state.cornerBottomLeft = enabled;
          this.state.cornerBottomRight = enabled;
        }
        else if (key === 'searchProvider') this.state.searchProvider = String(command.value);
        else if (key === 'restoreTabs') this.state.restoreTabs = Boolean(command.value);
        else if (key === 'homeWallpaper') this.state.homeWallpaper = String(command.value);
        else if (key === 'homeFavoritesMode') this.state.homeFavoritesMode = command.value as BrowserState['homeFavoritesMode'];
        else if (key === 'homeHistoryMode') this.state.homeHistoryMode = command.value as BrowserState['homeHistoryMode'];
        else if (key === 'homeShowFavorites') {
          const on = Boolean(command.value);
          this.state.homeShowFavorites = on;
          this.state.homeFavoritesMode = on ? 'hover' : 'off';
        }
        else if (key === 'homeShowHistory') {
          const on = Boolean(command.value);
          this.state.homeShowHistory = on;
          this.state.homeHistoryMode = on ? 'hover' : 'off';
        }
        else if (key === 'transparency') this.state.transparency = Boolean(command.value);
        break;
      }
      case 'toggleDevTools': break;
      case 'openSettings': this.state.settingsOpen = true; this.state.panelPage = 'settings'; break;
      case 'openDownloads': this.state.settingsOpen = true; this.state.panelPage = 'downloads'; break;
      case 'openDownloadsFolder': break;
      case 'openPrivacy': this.state.settingsOpen = true; this.state.panelPage = 'privacy'; break;
      case 'openHistory': this.state.settingsOpen = true; this.state.panelPage = 'history'; break;
      case 'openBookmarks': this.state.settingsOpen = true; this.state.panelPage = 'bookmarks'; break;
      case 'restoreClosedTab': this.state.recentlyClosedCount = Math.max(0, (this.state.recentlyClosedCount ?? 1) - 1); break;
      case 'saveNamedSession': {
        const session = { name: command.name, tabs: this.state.tabs.map(({ title, url, pinned, group }) => ({ title, url, pinned: !!pinned, group })) };
        this.state.namedSessions = [...(this.state.namedSessions ?? []).filter((item) => item.name !== command.name), session];
        break;
      }
      case 'restoreNamedSession': {
        const session = this.state.namedSessions?.find((item) => item.name === command.name);
        session?.tabs.forEach((tab) => this.state.tabs.push({ ...tab, id: `restore-${Date.now()}-${this.state.tabs.length}`, host: new URL(tab.url).host, workspaceId: this.state.activeWorkspaceId }));
        break;
      }
      case 'deleteNamedSession': this.state.namedSessions = (this.state.namedSessions ?? []).filter((item) => item.name !== command.name); break;
      case 'clearHistory': this.state.history = []; break;
      case 'clearBrowsingData': this.state.history = []; break;
      case 'removeBookmark': this.state.bookmarks = (this.state.bookmarks ?? []).filter((item) => item.url !== command.url); break;
      case 'importBookmarks': this.state.bookmarks = [...(this.state.bookmarks ?? []), ...command.items.map((item) => ({ ...item, added_at: Date.now() }))]; break;
      case 'setProtectionEnabled': this.state.protectionEnabled = command.enabled; break;
      case 'setSitePermission': {
        const permissions = this.state.sitePermissions ?? [];
        const existing = permissions.find((item) => item.site === command.site && item.permission === command.permission);
        if (existing) existing.allowed = command.allowed;
        else permissions.push({ site: command.site, permission: command.permission, allowed: command.allowed });
        this.state.sitePermissions = permissions;
        break;
      }
      case 'setSiteProtectionException': {
        const exceptions = this.state.protectionExceptions ?? [];
        this.state.protectionExceptions = command.enabled ? [...new Set([...exceptions, command.site])] : exceptions.filter((site) => site !== command.site);
        break;
      }
      case 'openSiteData': break;
      case 'closeSettings': this.state.settingsOpen = false; break;
    }
    this.emit();
  }
  private emit() { const snapshot = structuredClone(this.state); this.listeners.forEach((listener) => listener(snapshot)); }
}
