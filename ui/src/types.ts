export type LayoutMode = 'vertical' | 'compact';
export type Theme = 'dark' | 'light' | 'system';
export type TabStatus = 'default' | 'sleeping' | 'unread' | 'audio';

export interface BrowserTab {
  id: string;
  title: string;
  host: string;
  url: string;
  faviconDataUrl?: string | null;
  workspaceId: string;
  active?: boolean;
  pinned?: boolean;
  group?: string | null;
  status?: TabStatus;
  loading?: boolean;
  memoryMiB?: number;
}

export interface Workspace { id: string; name: string; color: string; }
export interface Download { id: string; name: string; progress?: number | null; bytes?: string; done?: boolean; status?: 'downloading' | 'complete' | 'failed' | 'cancelled'; error?: string; }
export interface BrowserState {
  tabs: BrowserTab[];
  workspaces: Workspace[];
  activeWorkspaceId: string;
  canBack: boolean;
  canForward: boolean;
  isLoading: boolean;
  isPrivate: boolean;
  sidebarCollapsed: boolean;
  sidebarRevealed?: boolean;
  sidebarHover?: boolean;
  sidebarWidth?: number;
  sidebarCollapsedWidth?: number;
  addressHover?: boolean;
  minimalChrome?: boolean;
  toolbarRevealed?: boolean;
  cornerRadius?: number;
  cornerTopLeft?: boolean;
  cornerTopRight?: boolean;
  cornerBottomLeft?: boolean;
  cornerBottomRight?: boolean;
  transparency?: boolean;
  layout: LayoutMode;
  theme: Theme;
  accent: string;
  sidebarSide: 'left' | 'right';
  density: 'compact' | 'comfortable';
  textSize?: 'default' | 'large';
  reduceMotion?: boolean;
  highContrast?: boolean;
  strongFocus?: boolean;
  gestures?: { left: string; right: string; up: string; down: string };
  downloadsDirectory?: string;
  askDownloadLocation?: boolean;
  keyboardShortcuts?: { focusAddress: string; commandPalette: string; newTab: string; closeTab: string };
  namedSessions?: { name: string; tabs: { title: string; url: string; pinned: boolean; group?: string | null }[] }[];
  sitePermissions?: { site: string; permission: string; allowed: boolean }[];
  searchProvider?: string;
  restoreTabs?: boolean;
  homeWallpaper?: string;
  homeFavoritesMode?: 'hover' | 'always' | 'off';
  homeHistoryMode?: 'hover' | 'always' | 'off';
  homeShowFavorites?: boolean;
  homeShowHistory?: boolean;
  customWallpapers?: string[];
  settingsOpen: boolean;
  panelPage?: 'settings' | 'downloads' | 'privacy' | 'history' | 'bookmarks';
  bookmarks?: { title: string; url: string; added_at: number }[];
  history?: { title: string; url: string; visited_at: number }[];
  protectionEnabled?: boolean;
  activeSite?: string | null;
  protectionExceptions?: string[];
  recentlyClosedCount?: number;
  downloads: Download[];
  engine: { trackerCount: number | null; sandbox: boolean; memoryMiB: number | null };
}

export type BrowserCommand =
  | { type: 'navigate'; url: string }
  | { type: 'createTab'; url?: string }
  | { type: 'closeTab'; id: string }
  | { type: 'togglePinned'; id: string }
  | { type: 'setTabGroup'; id: string; name: string | null }
  | { type: 'activateTab'; id: string }
  | { type: 'reload'; id: string }
  | { type: 'back'; id: string }
  | { type: 'forward'; id: string }
  | { type: 'stop'; id: string }
  | { type: 'toggleDevTools' }
  | { type: 'openSettings' }
  | { type: 'openMenu' }
  | { type: 'closeSettings' }
  | { type: 'openDownloads' }
  | { type: 'openPrivacy' }
  | { type: 'openHistory' }
  | { type: 'openBookmarks' }
  | { type: 'restoreClosedTab' }
  | { type: 'setSitePermission'; site: string; permission: string; allowed: boolean }
  | { type: 'saveNamedSession'; name: string }
  | { type: 'restoreNamedSession'; name: string }
  | { type: 'deleteNamedSession'; name: string }
  | { type: 'clearHistory' }
  | { type: 'clearBrowsingData'; range: 'hour' | 'day' | 'week' | 'month' | 'all' }
  | { type: 'removeBookmark'; url: string }
  | { type: 'importBookmarks'; items: { title: string; url: string; added_at: number }[] }
  | { type: 'setProtectionEnabled'; enabled: boolean }
  | { type: 'setSiteProtectionException'; site: string; enabled: boolean }
  | { type: 'openSiteData' }
  | { type: 'cancelDownload'; id: string }
  | { type: 'retryDownload'; id: string }
  | { type: 'dismissDownload'; id: string }
  | { type: 'openDownloadedFile'; id: string }
  | { type: 'showDownloadFolder'; id: string }
  | { type: 'openDownloadsFolder' }
  | { type: 'chooseDownloadFolder' }
  | { type: 'focusPage' }
  | { type: 'setChromeFocus'; focused: boolean }
  | { type: 'setChromeHover'; area: 'sidebar' | 'toolbar'; hovered: boolean }
  | { type: 'windowClose' }
  | { type: 'windowMinimize' }
  | { type: 'windowMaximize' }
  | { type: 'windowDrag' }
  | { type: 'pointerTrace'; stage: string; detail: string }
  | { type: 'setPreference'; key: string; value: string | number | boolean }
  | { type: 'chooseWallpaper' }
  | { type: 'removeCustomWallpaper'; name: string };

export interface BrowserBridge {
  getState(): Promise<BrowserState>;
  dispatch(command: BrowserCommand): Promise<void>;
  subscribe(listener: (state: BrowserState) => void): () => void;
}
