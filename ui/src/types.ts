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
  searchProvider?: string;
  restoreTabs?: boolean;
  homeWallpaper?: string;
  homeFavoritesMode?: 'hover' | 'always' | 'off';
  homeHistoryMode?: 'hover' | 'always' | 'off';
  homeShowFavorites?: boolean;
  homeShowHistory?: boolean;
  customWallpapers?: string[];
  settingsOpen: boolean;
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
  | { type: 'cancelDownload'; id: string }
  | { type: 'retryDownload'; id: string }
  | { type: 'dismissDownload'; id: string }
  | { type: 'openDownloadedFile'; id: string }
  | { type: 'showDownloadFolder'; id: string }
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
