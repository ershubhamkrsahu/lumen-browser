import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { ChangeEvent } from 'react';
import type { CSSProperties } from 'react';
import {
  AudioLines,
  Check,
  Compass,
  ChevronLeft,
  ChevronRight,
  Command,
  Download,
  Ellipsis,
  Globe,
  LayoutPanelLeft,
  Lock,
  Minus,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  RotateCw,
  Search,
  Settings,
  ShieldCheck,
  Route,
  Square,
  X,
} from 'lucide-react';
import type { BrowserBridge, BrowserState, BrowserTab } from './types';
import { activeTabJustBecameInactive } from './tabMenuState';
import { addressSubmission, DEFAULT_SEARCH_PROVIDER, looksLikeSearchQuery } from './addressSubmission';
import {
  Button,
  ColorPicker,
  Icon,
  IconButton,
  ListRow,
  MenuItem,
  MenuLabel,
  Modal,
  Picker,
  Popover,
  SegmentedControl,
  SettingsRow,
  Stepper,
  Switch,
  TextField,
  accentStyle,
} from './ui';
import './ui/tokens.css';
import './ui/ui.css';
import './styles.css';

const themeOptions = [
  { value: 'system', label: 'System' },
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Dark' },
] as const;

const densityOptions = [
  { value: 'comfortable', label: 'Comfortable' },
  { value: 'compact', label: 'Compact' },
] as const;

const textSizeOptions = [
  { value: 'default', label: 'Default' },
  { value: 'large', label: 'Larger' },
] as const;

const dataRangeOptions = [
  { value: 'hour', label: 'Last hour' },
  { value: 'day', label: 'Last day' },
  { value: 'week', label: 'Last week' },
  { value: 'month', label: 'Last month' },
  { value: 'all', label: 'All time' },
] as const;
const keyboardShortcutRows = [
  ['focusAddress', 'Focus address bar', 'Ctrl+L'],
  ['commandPalette', 'Open command palette', 'Ctrl+K'],
  ['newTab', 'New tab', 'Ctrl+T'],
  ['closeTab', 'Close current tab', 'Ctrl+W'],
] as const;

const homeDisplayOptions = [
  { value: 'hover', label: 'On hover' },
  { value: 'always', label: 'Always' },
  { value: 'off', label: 'Off' },
] as const;

const layoutOptions = [
  { value: 'vertical', label: 'Sidebar' },
  { value: 'compact', label: 'Compact' },
] as const;

const sideOptions = [
  { value: 'left', label: 'Left' },
  { value: 'right', label: 'Right' },
] as const;
const startupOptions = [
  { value: 'restore', label: 'Previous tabs' },
  { value: 'home', label: 'Home page' },
] as const;

const searchEngines = [
  { id: 'duckduckgo', name: 'DuckDuckGo', url: 'https://duckduckgo.com/?q={query}' },
  { id: 'google', name: 'Google', url: 'https://www.google.com/search?q={query}' },
  { id: 'brave', name: 'Brave', url: 'https://search.brave.com/search?q={query}' },
  { id: 'startpage', name: 'Startpage', url: 'https://www.startpage.com/sp/search?query={query}' },
  { id: 'kagi', name: 'Kagi', url: 'https://kagi.com/search?q={query}' },
  { id: 'bing', name: 'Bing', url: 'https://www.bing.com/search?q={query}' },
] as const;

const builtInWallpapers = [
  { value: 'preset:nordic-mist.jpg', label: 'Nordic Mist', src: 'wallpapers/nordic-mist.jpg' },
  { value: 'preset:liquid-prism.jpg', label: 'Liquid Prism', src: 'wallpapers/liquid-prism.jpg' },
  { value: 'preset:warm-dunes.jpg', label: 'Warm Dunes', src: 'wallpapers/warm-dunes.jpg' },
  { value: 'preset:alpine-lake.jpg', label: 'Alpine Lake', src: 'wallpapers/alpine-lake.jpg' },
] as const;

function matchSearchEngine(provider?: string) {
  const value = (provider ?? DEFAULT_SEARCH_PROVIDER).toLowerCase();
  return searchEngines.find((engine) => value.includes(engine.id)) ?? null;
}

function SearchEngineIcon({ provider }: { provider?: string }) {
  const id = matchSearchEngine(provider)?.id;
  if (id === 'google') {
    return (
      <svg className="engine-icon" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
        <path fill="#4285F4" d="M17.64 9.2c0-.64-.06-1.25-.16-1.84H9v3.48h4.84a4.14 4.14 0 0 1-1.8 2.72v2.26h2.91c1.7-1.57 2.69-3.88 2.69-6.62Z" />
        <path fill="#34A853" d="M9 18c2.43 0 4.47-.8 5.96-2.18l-2.91-2.26c-.8.54-1.83.86-3.05.86-2.35 0-4.34-1.58-5.05-3.71H.95v2.33A9 9 0 0 0 9 18Z" />
        <path fill="#FBBC05" d="M3.95 10.71A5.41 5.41 0 0 1 3.67 9c0-.59.1-1.17.28-1.71V4.96H.95A9 9 0 0 0 0 9c0 1.45.35 2.82.95 4.04l3-2.33Z" />
        <path fill="#EA4335" d="M9 3.58c1.32 0 2.51.45 3.44 1.35l2.58-2.59C13.46.89 11.43 0 9 0A9 9 0 0 0 .95 4.96l3 2.33C4.66 5.16 6.65 3.58 9 3.58Z" />
      </svg>
    );
  }
  if (id === 'duckduckgo') {
    return (
      <svg className="engine-icon" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
        <circle cx="9" cy="9" r="8.5" fill="#DE5833" />
        <path fill="#FFF" d="M7.2 4.3c2.1 0 3.7 1.3 3.7 3.2 0 .7-.2 1.3-.5 1.8l2.5.4c.5.1.7.7.2 1-.7.5-1.7.7-2.6.6.1 1-.3 2.1-1.1 2.7H6.6c-.8-.9-1.2-2.2-1.2-3.7V7.4c0-1.8.8-3.1 1.8-3.1Z" />
        <circle cx="8.4" cy="7.2" r=".8" fill="#1F2937" />
      </svg>
    );
  }
  if (id === 'brave') {
    return (
      <svg className="engine-icon" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
        <path fill="#FB542B" d="M9 1 2.6 3.5l1 7.3L9 17l5.4-6.2 1-7.3L9 1Z" />
        <path fill="#FFF" d="M9 4.2 5.4 6l.5 4.4L9 13.8l3.1-3.4.5-4.4L9 4.2Zm0 2.2 1.7.9-.3 2.1L9 10.9 7.6 9.4l-.3-2.1L9 6.4Z" />
      </svg>
    );
  }
  if (id === 'startpage') {
    return (
      <svg className="engine-icon" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
        <circle cx="8" cy="8" r="5.5" fill="none" stroke="#4D6AFF" strokeWidth="2.2" />
        <path stroke="#6366F1" strokeWidth="2.4" strokeLinecap="round" d="m12.2 12.2 3.8 3.8" />
        <circle cx="8" cy="8" r="2" fill="#22C55E" />
      </svg>
    );
  }
  if (id === 'kagi') {
    return (
      <svg className="engine-icon" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
        <circle cx="9" cy="9" r="8" fill="#FFB319" />
        <path fill="#1E293B" d="M6.2 4.8h2v3.6l3.4-3.6h2.4l-3.8 4 4 4.4h-2.5L8.2 9.4v3.8h-2V4.8Z" />
      </svg>
    );
  }
  if (id === 'bing') {
    return (
      <svg className="engine-icon" width="15" height="15" viewBox="0 0 18 18" aria-hidden="true">
        <path fill="#008373" d="M4 2v11.7l3.3 2.1 6.7-3.8V8.4L8.6 6.5l1.1 2.7 1.9.9-4.3 2.4V3.4L4 2Z" />
      </svg>
    );
  }
  return <Icon as={Search} size="sm" />;
}

function matchesShortcut(event: KeyboardEvent, shortcut: string | undefined, fallback: string) {
  const modifiers = [
    event.ctrlKey || event.metaKey ? 'Ctrl' : '',
    event.altKey ? 'Alt' : '',
    event.shiftKey ? 'Shift' : '',
  ].filter(Boolean);
  const pressed = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [...modifiers, pressed].join('+').toLowerCase() === (shortcut || fallback).toLowerCase();
}

function shellClasses(state: BrowserState, base: string) {
  return `${base} theme-${state.theme} density-${state.density} text-size-${state.textSize ?? 'default'}${state.minimalChrome ? ' minimal-chrome' : ''}${state.highContrast ? ' high-contrast' : ''}${state.strongFocus ? ' strong-focus' : ''}${state.reduceMotion ? ' reduce-motion' : ''}`;
}

function shellStyle(state: BrowserState): CSSProperties {
  const radius = state.cornerRadius ?? 10;
  return {
    ...accentStyle(state.accent),
    '--corner-tl': `${(state.cornerTopLeft ?? true) ? radius : 0}px`,
    '--corner-tr': `${(state.cornerTopRight ?? true) ? radius : 0}px`,
    '--corner-bl': `${(state.cornerBottomLeft ?? false) ? radius : 0}px`,
    '--corner-br': `${(state.cornerBottomRight ?? false) ? radius : 0}px`,
  } as CSSProperties;
}

export function BrowserShell({ bridge }: { bridge: BrowserBridge }) {
  const [state, setState] = useState<BrowserState | null>(null);
  const [omnibox, setOmnibox] = useState('');
  const [focused, setFocused] = useState(false);
  const [palette, setPalette] = useState(false);
  const [query, setQuery] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  useEffect(() => { bridge.getState().then(setState); return bridge.subscribe(setState); }, [bridge]);
  useEffect(() => {
    const shellWindow = window as Window & { __lumenOpenPalette?: () => void };
    shellWindow.__lumenOpenPalette = () => setPalette(true);
    return () => { delete shellWindow.__lumenOpenPalette; };
  }, []);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setPalette(false);
        setFocused(false);
        inputRef.current?.blur();
        return;
      }
      const target = event.target;
      if (target instanceof HTMLElement && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName))) return;
      const shortcuts = state?.keyboardShortcuts;
      const matches = (key: keyof NonNullable<BrowserState['keyboardShortcuts']>, fallback: string) => matchesShortcut(event, shortcuts?.[key], fallback);
      if (matches('focusAddress', 'Ctrl+L')) {
        event.preventDefault();
        setFocused(true);
        inputRef.current?.focus();
        inputRef.current?.select();
      } else if (matches('commandPalette', 'Ctrl+K')) {
        event.preventDefault();
        setPalette(true);
      } else if (matches('newTab', 'Ctrl+T')) {
        event.preventDefault();
        bridge.dispatch({ type: 'createTab' });
      } else if (matches('closeTab', 'Ctrl+W')) {
        event.preventDefault();
        const active = state?.tabs.find((tab) => tab.active) ?? state?.tabs[0];
        if (active) bridge.dispatch({ type: 'closeTab', id: active.id });
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [bridge, state]);
  if (!state) return <div className="boot">Starting Lumen shell…</div>;
  const chrome = new URLSearchParams(window.location.search).get('chrome');
  if (chrome === 'sidebar') return <SidebarChrome state={state} bridge={bridge} />;
  if (chrome === 'toolbar') return <ToolbarChrome state={state} bridge={bridge} />;
  if (chrome === 'settings' || (!chrome && state.settingsOpen)) return state.panelPage === 'settings' || !state.panelPage
    ? <SettingsChrome state={state} bridge={bridge} />
    : <PagePanel state={state} bridge={bridge} />;
  const active = state.tabs.find((tab) => tab.active) ?? state.tabs[0];
  const visibleTabs = state.tabs.filter((tab) => tab.workspaceId === state.activeWorkspaceId);
  const submit = () => {
    const command = addressSubmission(omnibox);
    if (!command) return;
    bridge.dispatch(command);
    setFocused(false);
    inputRef.current?.blur();
  };
  const filteredTabs = state.tabs.filter((tab) => `${tab.title} ${tab.host}`.toLowerCase().includes(query.toLowerCase()));
  return (
    <div
      className={shellClasses(state, `browser-shell layout-${state.layout} sidebar-${state.sidebarSide}`)}
      style={shellStyle(state)}
    >
      <aside className={`sidebar ${state.sidebarCollapsed ? 'collapsed' : ''}`}>
        <div className="brand">
          <Icon as={Route} />
          <span>Lumen</span>
          <IconButton
            className="rail-toggle"
            label={state.sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
            onClick={() => bridge.dispatch({ type: 'setPreference', key: 'sidebarCollapsed', value: !state.sidebarCollapsed })}
          >
            {state.sidebarCollapsed ? <Icon as={PanelLeftOpen} size="sm" /> : <Icon as={PanelLeftClose} size="sm" />}
          </IconButton>
        </div>
        <div className="essentials">
          <div className="section-label">Essentials</div>
          {['GitHub', 'Mail', 'Docs', 'Localhost'].map((item) => (
            <ListRow key={item} className="essential" icon={<Icon as={Globe} size="sm" />} title={item} />
          ))}
        </div>
        <div className="tab-list">
          <div className="section-row">
            <span className="section-label">{state.workspaces.find((workspace) => workspace.id === state.activeWorkspaceId)?.name}</span>
            <IconButton label="Create tab" onClick={() => bridge.dispatch({ type: 'createTab' })}>
              <Icon as={Plus} size="sm" />
            </IconButton>
          </div>
          {visibleTabs.map((tab) => (
            <TabItem
              key={tab.id}
              tab={tab}
              bridge={bridge}
              onActivate={() => bridge.dispatch({ type: 'activateTab', id: tab.id })}
              onClose={() => bridge.dispatch({ type: 'closeTab', id: tab.id })}
            />
          ))}
        </div>
        <div className="sidebar-footer">
          <Button variant="ghost" className="workspace">
            <span className="workspace-dot" />
            {state.workspaces.find((workspace) => workspace.id === state.activeWorkspaceId)?.name}
            <Icon as={Ellipsis} size="sm" />
          </Button>
          <Button variant="ghost" className="footer-action" onClick={() => bridge.dispatch({ type: 'openDownloads' })}>
            <Icon as={Download} size="sm" />
            <span>Downloads</span>
            {state.downloads.length > 0 ? <b>1</b> : null}
          </Button>
          <Button variant="ghost" className="footer-action" onClick={() => bridge.dispatch({ type: 'openSettings' })}>
            <Icon as={Settings} size="sm" />
            <span>Settings</span>
          </Button>
        </div>
      </aside>
      <main className="main-pane">
        <header className="toolbar">
          <div className="window-controls" aria-label="Window controls">
            <button className="traffic close" aria-label="Close window" />
            <button className="traffic minimize" aria-label="Minimize window" />
            <button className="traffic maximize" aria-label="Maximize window" />
          </div>
          <IconButton label="Back" disabled={!state.canBack} onClick={() => bridge.dispatch({ type: 'back', id: active.id })}>
            <Icon as={ChevronLeft} />
          </IconButton>
          <IconButton label="Forward" disabled={!state.canForward} onClick={() => bridge.dispatch({ type: 'forward', id: active.id })}>
            <Icon as={ChevronRight} />
          </IconButton>
          <IconButton
            label={state.isLoading ? 'Stop' : 'Reload'}
            onClick={() => bridge.dispatch({ type: state.isLoading ? 'stop' : 'reload', id: active.id } as never)}
          >
            {state.isLoading ? <Icon as={X} /> : <Icon as={RotateCw} />}
          </IconButton>
          <form className="toolbar-address" onSubmit={(event) => { event.preventDefault(); submit(); }}>
            <TextField
              inputRef={inputRef}
              value={focused ? omnibox : active.host || active.url}
              onChange={(event) => setOmnibox(event.target.value)}
              onFocus={() => { setFocused(true); setOmnibox(active.url); }}
              onBlur={() => setFocused(false)}
              aria-label="Address and search"
              placeholder="Search or enter address"
              leading={<Icon as={Lock} size="sm" />}
              trailing={<><kbd>Ctrl L</kbd><Icon as={ShieldCheck} size="sm" /></>}
              containerClassName="omnibox"
            />
          </form>
          <IconButton label="Open command palette" onClick={() => setPalette(true)}>
            <Icon as={Command} />
          </IconButton>
          <IconButton label="Main menu">
            <Icon as={Ellipsis} />
          </IconButton>
        </header>
        {focused ? (
          <Popover label="Address suggestions" role="dialog" className="omnibox-popover">
            <MenuLabel>Search Lumen</MenuLabel>
            <MenuItem onSelect={submit} icon={<Icon as={Search} size="sm" />} shortcut="Enter">
              Search or open {omnibox || 'a URL'}
            </MenuItem>
            <MenuLabel>Open tabs</MenuLabel>
            {state.tabs.slice(0, 4).map((tab) => (
              <ListRow
                key={tab.id}
                icon={<Icon as={Globe} size="sm" />}
                title={tab.title}
                meta={tab.host}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => { bridge.dispatch({ type: 'activateTab', id: tab.id }); setFocused(false); }}
              />
            ))}
          </Popover>
        ) : null}
        <div className="viewport-frame">
          <div className="page-ghost">
            <div className="page-topline">
              <span><Icon as={Lock} size="sm" />{active.host}</span>
              <span>{state.engine.sandbox ? 'Sandboxed renderer' : 'Engine protection unavailable'}</span>
            </div>
            <h1>{active.title}</h1>
            <p>WebKitGTK page viewport · {state.engine.memoryMiB ? `${state.engine.memoryMiB} MiB shell estimate` : 'memory unavailable'}</p>
            <div className="page-line" />
            <div className="page-line short" />
          </div>
        </div>
        {state.downloads.length > 0 ? <DownloadsPill state={state} /> : null}
      </main>
      {palette ? (
        <CommandPalette
          tabs={filteredTabs}
          query={query}
          setQuery={setQuery}
          onClose={() => setPalette(false)}
          onActivate={(id) => { bridge.dispatch({ type: 'activateTab', id }); setPalette(false); }}
          onNewTab={() => { bridge.dispatch({ type: 'createTab' }); setPalette(false); }}
        />
      ) : null}
    </div>
  );
}

function SidebarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const tabs = state.tabs.filter((tab) => tab.workspaceId === state.activeWorkspaceId);
  const [collapsedGroups, setCollapsedGroups] = useState<string[]>([]);
  const isCollapsedMode = state.sidebarCollapsed || state.layout === 'compact';
  const rail = isCollapsedMode && !state.minimalChrome && !state.sidebarRevealed;
  const topFlush = !!state.minimalChrome && !state.toolbarRevealed;
  const shellClass = shellClasses(
    state,
    `native-sidebar${state.transparency ? ' translucent' : ''}${state.sidebarSide === 'right' ? ' sidebar-right' : ''}${rail ? ' sidebar-collapsed' : ''}${topFlush ? ' top-flush' : ''}`,
  );
  const workspace = state.workspaces.find((item) => item.id === state.activeWorkspaceId)?.name ?? 'Research';
  const renderTab = (tab: BrowserTab) => (
    <TabItem
      key={tab.id}
      tab={tab}
      bridge={bridge}
      onActivate={() => bridge.dispatch({ type: 'activateTab', id: tab.id })}
      onClose={() => bridge.dispatch({ type: 'closeTab', id: tab.id })}
    />
  );
  const pinnedTabs = tabs.filter((tab) => tab.pinned);
  const plainTabs = tabs.filter((tab) => !tab.pinned && !tab.group);
  const groups = [...new Set(tabs.filter((tab) => !tab.pinned && tab.group).map((tab) => tab.group!))];
  return (
    <div
      className={shellClass}
      style={shellStyle(state)}
      onPointerEnter={() => bridge.dispatch({ type: 'setChromeHover', area: 'sidebar', hovered: true })}
      onPointerLeave={() => bridge.dispatch({ type: 'setChromeHover', area: 'sidebar', hovered: false })}
    >
      <div className="sidebar-heading">
        <span>{workspace}</span>
        <IconButton label="New tab" variant="toolbar" onClick={() => bridge.dispatch({ type: 'createTab' })}>
          <Icon as={Plus} size="sm" />
        </IconButton>
        <IconButton
          label={isCollapsedMode ? 'Expand sidebar' : 'Collapse sidebar'}
          variant="toolbar"
          onClick={() => {
            if (isCollapsedMode) {
              if (state.layout === 'compact') {
                bridge.dispatch({ type: 'setPreference', key: 'layout', value: 'vertical' });
              }
              bridge.dispatch({ type: 'setPreference', key: 'sidebarCollapsed', value: false });
            } else {
              bridge.dispatch({ type: 'setPreference', key: 'sidebarCollapsed', value: true });
            }
          }}
        >
          {isCollapsedMode ? <Icon as={PanelLeftOpen} size="sm" /> : <Icon as={PanelLeftClose} size="sm" />}
        </IconButton>
      </div>
      <div className="tab-list">
        {pinnedTabs.length > 0 ? <div className="tab-group-heading pinned-heading">Pinned</div> : null}
        {pinnedTabs.map(renderTab)}
        {plainTabs.map(renderTab)}
        {groups.map((group) => (
          <section className="tab-group" key={group}>
            <button
              className="tab-group-heading"
              aria-expanded={!collapsedGroups.includes(group)}
              onClick={() => setCollapsedGroups((items) => items.includes(group) ? items.filter((item) => item !== group) : [...items, group])}
            >
              <span>{collapsedGroups.includes(group) ? '▸' : '▾'}</span>
              {group}
            </button>
            {!collapsedGroups.includes(group) && tabs.filter((tab) => !tab.pinned && tab.group === group).map(renderTab)}
          </section>
        ))}
      </div>
      <Button variant="ghost" className="footer-action" onClick={() => bridge.dispatch({ type: 'openDownloads' })}>
        <Icon as={Download} size="sm" />
        <span>Downloads</span>
        {state.downloads.length > 0 ? <b>{state.downloads.filter((item) => item.status === 'downloading').length || state.downloads.length}</b> : null}
      </Button>
    </div>
  );
}

const browserPages = [
  ['settings', 'Settings', 'openSettings'], ['downloads', 'Downloads', 'openDownloads'],
  ['privacy', 'Privacy & Security', 'openPrivacy'], ['history', 'History', 'openHistory'],
  ['bookmarks', 'Bookmarks', 'openBookmarks'],
] as const;

function PageNavigation({ page, bridge }: { page: NonNullable<BrowserState['panelPage']>; bridge: BrowserBridge }) {
  return <nav className="page-navigation" aria-label="Browser pages">
    {browserPages.map(([id, label, type]) => <Button key={id} variant={id === page ? 'secondary' : 'ghost'} aria-current={id === page ? 'page' : undefined} onClick={() => bridge.dispatch({ type })}>{label}</Button>)}
  </nav>;
}

function PagePanel({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const [dataRange, setDataRange] = useState<'hour' | 'day' | 'week' | 'month' | 'all'>('all');
  const [downloadDirectory, setDownloadDirectory] = useState(state.downloadsDirectory ?? '');
  const bookmarkFile = useRef<HTMLInputElement>(null);
  useEffect(() => setDownloadDirectory(state.downloadsDirectory ?? ''), [state.downloadsDirectory]);
  const page = state.panelPage ?? 'downloads';
  const heading = browserPages.find(([id]) => id === page)?.[1] ?? 'Downloads';
  const openUrl = (url: string) => bridge.dispatch({ type: 'createTab', url });
  const exportBookmarks = () => {
    const blob = new Blob([JSON.stringify(state.bookmarks ?? [], null, 2)], { type: 'application/json' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = 'lumen-bookmarks.json';
    link.click();
    URL.revokeObjectURL(link.href);
  };
  const exportBookmarksHtml = () => {
    const escape = (value: string) => value.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
    const anchors = (state.bookmarks ?? []).map((item) => `<DT><A HREF="${escape(item.url)}">${escape(item.title)}</A>`).join('\n');
    const blob = new Blob([`<!DOCTYPE NETSCAPE-Bookmark-file-1><META charset="utf-8"><TITLE>Bookmarks</TITLE><H1>Bookmarks</H1><DL><p>${anchors}</DL>`], { type: 'text/html' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = 'lumen-bookmarks.html';
    link.click();
    URL.revokeObjectURL(link.href);
  };
  const importBookmarks = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file || file.size > 10_000_000) return;
    try {
      const contents = await file.text();
      let rows: { title?: unknown; url?: unknown }[];
      if (contents.trimStart().startsWith('<')) {
        const document = new DOMParser().parseFromString(contents, 'text/html');
        rows = [...document.querySelectorAll('a[href]')].map((anchor) => ({ title: anchor.textContent?.trim() || anchor.getAttribute('href'), url: anchor.getAttribute('href') }));
      } else {
        const parsed: unknown = JSON.parse(contents);
        if (!Array.isArray(parsed)) return;
        rows = parsed;
      }
      const items = rows.flatMap((row) => {
        if (typeof row?.url !== 'string' || typeof row?.title !== 'string') return [];
        try {
          const url = new URL(row.url);
          if (!['http:', 'https:'].includes(url.protocol) || row.title.length > 512) return [];
          return [{ title: row.title, url: url.href, added_at: Date.now() }];
        } catch { return []; }
      });
      bridge.dispatch({ type: 'importBookmarks', items });
    } catch { /* Invalid bookmark export; keep current bookmarks intact. */ }
  };
  return (
    <div className={shellClasses(state, `settings-page${state.minimalChrome ? ' top-flush' : ''}`)} style={shellStyle(state)}>
      <div className="settings-content">
        <div className="settings-page-heading">
          <IconButton label="Return to browser" onClick={() => bridge.dispatch({ type: 'closeSettings' })}><Icon as={ChevronLeft} /></IconButton>
          <div><span className="eyebrow">Browser tools</span><h1>{heading}</h1><p>Manage saved items and browser preferences.</p></div>
        </div>
        <PageNavigation page={page} bridge={bridge} />
        {page === 'downloads' ? <section className="settings-section">
          <div className="settings-card download-preferences">
            <SettingsRow label="Save files to" description={state.downloadsDirectory || 'System Downloads folder'}>
              <TextField aria-label="Download folder path" value={downloadDirectory} onChange={(event) => setDownloadDirectory(event.target.value)} onBlur={() => bridge.dispatch({ type: 'setPreference', key: 'downloadsDirectory', value: downloadDirectory })} placeholder="Use system default" />
              <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'chooseDownloadFolder' })}>Choose folder</Button>
              <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'openDownloadsFolder' })}>Open folder</Button>
            </SettingsRow>
            <SettingsRow label="Ask where to save each file" description="Choose a destination when a download starts.">
              <Switch checked={!!state.askDownloadLocation} onChange={(enabled) => bridge.dispatch({ type: 'setPreference', key: 'askDownloadLocation', value: enabled })} label="Ask where to save each file" />
            </SettingsRow>
          </div>
          <div className="settings-card">
          {state.downloads.length ? state.downloads.map((item) => <SettingsRow key={item.id} label={item.name} description={item.error || item.bytes || item.status || ''}>
            {item.status === 'downloading' && item.progress != null ? <div className="download-row-progress" role="progressbar" aria-label={`Downloading ${item.name}`} aria-valuenow={Math.round(item.progress * 100)} aria-valuemin={0} aria-valuemax={100}><span style={{ width: `${Math.round(item.progress * 100)}%` }} /></div> : null}
            {item.status === 'downloading' ? <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'cancelDownload', id: item.id })}>Cancel</Button> : null}
            {item.status === 'failed' ? <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'retryDownload', id: item.id })}>Retry</Button> : null}
            {item.status === 'complete' ? <><Button variant="secondary" onClick={() => bridge.dispatch({ type: 'openDownloadedFile', id: item.id })}>Open</Button><Button variant="ghost" onClick={() => bridge.dispatch({ type: 'showDownloadFolder', id: item.id })}>Show in folder</Button></> : null}
            {item.status !== 'downloading' ? <Button variant="ghost" onClick={() => bridge.dispatch({ type: 'dismissDownload', id: item.id })}>Dismiss</Button> : null}
          </SettingsRow>) : <p className="settings-note">No downloads yet</p>}
          </div>
        </section> : null}
        {page === 'privacy' ? <section className="settings-section"><h2>Privacy &amp; Security</h2><div className="settings-card">
          <SettingsRow label="Tracking protection" description="Protection applies to eligible pages as they load."><Switch checked={!!state.protectionEnabled} onChange={(enabled) => bridge.dispatch({ type: 'setProtectionEnabled', enabled })} label="Tracking protection" /></SettingsRow>
          {state.activeSite ? <SettingsRow label={`Protection exception for ${state.activeSite}`}><Switch checked={!!state.protectionExceptions?.includes(state.activeSite)} onChange={(enabled) => bridge.dispatch({ type: 'setSiteProtectionException', site: state.activeSite!, enabled })} label="Disable protection for this site" /></SettingsRow> : null}
          {state.activeSite ? (['camera', 'microphone', 'location', 'notifications'] as const).map((permission) => {
            const allowed = !!state.sitePermissions?.some((item) => item.site === state.activeSite && item.permission === permission && item.allowed);
            const label = permission[0].toUpperCase() + permission.slice(1);
            return <SettingsRow key={permission} label={label} description="Blocked by default unless allowed for this site.">
              <Switch checked={allowed} onChange={(enabled) => bridge.dispatch({ type: 'setSitePermission', site: state.activeSite!, permission, allowed: enabled })} label={`${label} for ${state.activeSite}`} />
            </SettingsRow>;
          }) : null}
          <SettingsRow label="Clear browsing data" description="Clear history, cookies, site storage, and cached files for a time range.">
            <Picker label="Time range" value={dataRange} options={dataRangeOptions} onChange={setDataRange} />
            <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'clearBrowsingData', range: dataRange })}>Clear data</Button>
          </SettingsRow>
          <SettingsRow label="Site data" description="Inspect and clear stored data for websites."><Button variant="secondary" onClick={() => bridge.dispatch({ type: 'openSiteData' })}>Inspect site data</Button></SettingsRow>
        </div></section> : null}
        {page === 'history' ? <section className="settings-section"><div className="settings-card">
          {state.history?.length ? <SettingsRow label="Clear browsing history"><Button variant="secondary" onClick={() => bridge.dispatch({ type: 'clearHistory' })}>Clear history</Button></SettingsRow> : null}
          {(state.history ?? []).slice().reverse().map((item, i) => <SettingsRow key={`${item.visited_at}-${i}`} label={item.title || item.url} description={item.url}><Button variant="secondary" onClick={() => openUrl(item.url)}>Open</Button></SettingsRow>)}
          {!state.history?.length ? <p className="settings-note">No recent pages</p> : null}
        </div></section> : null}
        {page === 'bookmarks' ? <section className="settings-section">
          <div className="settings-card">
            <SettingsRow label="Import or export bookmarks" description="Lumen bookmark JSON format.">
              <input ref={bookmarkFile} type="file" accept="application/json,.json" hidden onChange={importBookmarks} />
              <Button variant="secondary" onClick={() => bookmarkFile.current?.click()}>Import</Button>
              <Button variant="secondary" onClick={exportBookmarks}>Export JSON</Button>
              <Button variant="secondary" onClick={exportBookmarksHtml}>Export HTML</Button>
            </SettingsRow>
          </div>
          <div className="settings-card">
          {(state.bookmarks ?? []).map((item) => <SettingsRow key={item.url} label={item.title || item.url} description={item.url}><Button variant="secondary" onClick={() => openUrl(item.url)}>Open</Button><Button variant="ghost" onClick={() => bridge.dispatch({ type: 'removeBookmark', url: item.url })}>Remove</Button></SettingsRow>)}
          {!state.bookmarks?.length ? <p className="settings-note">No bookmarks yet</p> : null}
          </div>
        </section> : null}
      </div>
    </div>
  );
}

function SettingsChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const [shortcutSearch, setShortcutSearch] = useState('');
  const [sessionName, setSessionName] = useState('');
  const settingsFile = useRef<HTMLInputElement>(null);
  const currentProvider = state.searchProvider ?? DEFAULT_SEARCH_PROVIDER;
  const isPresetProvider = searchEngines.some((engine) => engine.url === currentProvider);
  const [customSearchEnabled, setCustomSearchEnabled] = useState(!isPresetProvider);
  const [customProvider, setCustomProvider] = useState(currentProvider);
  const customInputRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    setCustomProvider(currentProvider);
    if (!searchEngines.some((engine) => engine.url === currentProvider)) {
      setCustomSearchEnabled(true);
    }
  }, [currentProvider]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        bridge.dispatch({ type: 'closeSettings' });
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [bridge]);
  const set = (key: string, value: string | number | boolean) => bridge.dispatch({ type: 'setPreference', key, value });
  const portableSettings = {
    theme: state.theme, accent: state.accent, density: state.density, textSize: state.textSize ?? 'default',
    reduceMotion: !!state.reduceMotion, highContrast: !!state.highContrast, strongFocus: !!state.strongFocus, layout: state.layout,
    sidebarSide: state.sidebarSide, restoreTabs: state.restoreTabs ?? true, searchProvider: currentProvider,
  };
  const exportSettings = () => {
    const blob = new Blob([JSON.stringify({ format: 'lumen-settings', version: 1, settings: portableSettings }, null, 2)], { type: 'application/json' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = 'lumen-settings.json';
    link.click();
    URL.revokeObjectURL(link.href);
  };
  const importSettings = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file || file.size > 1_000_000) return;
    try {
      const imported = JSON.parse(await file.text());
      if (imported?.format !== 'lumen-settings' || imported?.version !== 1 || !imported.settings || typeof imported.settings !== 'object') return;
      const allowed = new Set(Object.keys(portableSettings));
      for (const [key, value] of Object.entries(imported.settings)) {
        if (allowed.has(key) && ['string', 'number', 'boolean'].includes(typeof value)) set(key, value as string | number | boolean);
      }
    } catch { /* Invalid settings file; retain current preferences. */ }
  };
  const isCustomSearch = customSearchEnabled || !isPresetProvider;
  const roundedCorners = !!(
    (state.cornerTopLeft ?? true)
    && (state.cornerTopRight ?? true)
    && (state.cornerBottomLeft ?? false)
    && (state.cornerBottomRight ?? false)
  );
  const searchEngineOptions = [
    ...searchEngines.map((engine) => ({
      value: engine.url,
      label: engine.name,
      icon: <SearchEngineIcon provider={engine.url} />,
    })),
    {
      value: 'custom',
      label: 'Custom',
      icon: <Icon as={Search} size="sm" />,
    },
  ];
const gestureActionOptions = [
  { value: 'none', label: 'Off' },
  { value: 'back', label: 'Go back' },
  { value: 'forward', label: 'Go forward' },
  { value: 'reload', label: 'Reload page' },
  { value: 'newTab', label: 'New tab' },
  { value: 'closeTab', label: 'Close tab' },
  { value: 'restoreClosedTab', label: 'Restore closed tab' },
];

function matchesShortcut(event: KeyboardEvent, shortcut: string | undefined, fallback: string) {
  const key = shortcut || fallback;
  const modifiers = [
    event.ctrlKey || event.metaKey ? 'Ctrl' : '',
    event.altKey ? 'Alt' : '',
    event.shiftKey ? 'Shift' : '',
  ].filter(Boolean);
  const pressed = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [...modifiers, pressed].join('+').toLowerCase() === key.toLowerCase();
}

function ShortcutRecorder({ label, value, onChange }: { label: string; value: string; onChange: (shortcut: string) => void }) {
  const [recording, setRecording] = useState(false);
  return <TextField
    aria-label={label}
    readOnly
    value={recording ? 'Press a shortcut' : value}
    onFocus={() => setRecording(true)}
    onBlur={() => setRecording(false)}
    onKeyDown={(event) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === 'Escape') { setRecording(false); event.currentTarget.blur(); return; }
      if (!(event.ctrlKey || event.metaKey || event.altKey) || event.key.length !== 1) return;
      const parts = [event.ctrlKey || event.metaKey ? 'Ctrl' : '', event.altKey ? 'Alt' : '', event.shiftKey ? 'Shift' : '', event.key.toUpperCase()].filter(Boolean);
      onChange(parts.join('+'));
      setRecording(false);
      event.currentTarget.blur();
    }}
  />;
}
  const applyCustomProvider = () => {
    if (!isCustomSearch) return;
    const trimmed = customProvider.trim();
    if (trimmed.includes('{query}') && (trimmed.startsWith('https://') || trimmed.startsWith('http://localhost') || trimmed.startsWith('http://127.0.0.1'))) {
      set('searchProvider', trimmed);
    } else {
      setCustomProvider(currentProvider);
    }
  };
  const reset = () => {
    set('theme', 'system');
    set('accent', '#A65A3A');
    set('density', 'comfortable');
    set('textSize', 'default');
    set('reduceMotion', false);
    set('highContrast', false);
    set('strongFocus', false);
    setCustomSearchEnabled(false);
    set('searchProvider', DEFAULT_SEARCH_PROVIDER);
    set('layout', 'vertical');
    set('sidebarSide', 'left');
    set('sidebarCollapsed', false);
    set('sidebarHover', false);
    set('sidebarWidth', 240);
    set('sidebarCollapsedWidth', 36);
    set('addressHover', false);
    set('minimalChrome', false);
    set('cornerRadius', 10);
    set('roundedCorners', false);
    set('restoreTabs', true);
    set('homeWallpaper', '');
    set('homeFavoritesMode', 'hover');
    set('homeHistoryMode', 'hover');
    set('transparency', false);
  };
  const currentWallpaper = state.homeWallpaper ?? '';
  const customWallpapers = state.customWallpapers ?? [];
  const favoritesMode = state.homeFavoritesMode ?? (state.homeShowFavorites === false ? 'off' : 'hover');
  const historyMode = state.homeHistoryMode ?? (state.homeShowHistory === false ? 'off' : 'hover');
  return (
    <div className={shellClasses(state, `settings-page${state.minimalChrome ? ' top-flush' : ''}`)} style={shellStyle(state)}>
      <div className="settings-content">
        <div className="settings-page-heading">
          <IconButton label="Close Settings" onClick={() => bridge.dispatch({ type: 'closeSettings' })}>
            <Icon as={ChevronLeft} />
          </IconButton>
          <div>
            <span className="eyebrow">Browser preferences</span>
            <h1>Settings</h1>
            <p>Set up how Lumen looks and behaves. Websites keep their own appearance.</p>
          </div>
        </div>

        <PageNavigation page="settings" bridge={bridge} />

        <div className="settings-layout">
          <nav className="settings-categories" aria-label="Settings categories">
            {['appearance', 'startup', 'import-export', 'home-page', 'search', 'tabs', 'sidebar', 'privacy', 'keyboard', 'accessibility'].map((id) => {
              const label = id === 'home-page' ? 'Home page' : id === 'privacy' ? 'Privacy & security' : id === 'import-export' ? 'Import & export' : id[0].toUpperCase() + id.slice(1);
              return <a key={id} href={`#${id}`}>{label}</a>;
            })}
          </nav>
          <div className="settings-sections">

        <section className="settings-section" id="appearance">
          <h2>Appearance</h2>
          <div className="settings-card">
            <SettingsRow label="Theme" description="Applied to Lumen immediately.">
              <SegmentedControl label="Theme" value={state.theme} options={themeOptions} onChange={(value) => set('theme', value)} />
            </SettingsRow>
            <SettingsRow label="Accent" description="Used for focus, selection and active controls.">
              <ColorPicker value={state.accent} onChange={(value) => set('accent', value)} />
            </SettingsRow>
            <SettingsRow label="Density" description="Changes row and control height without hiding information.">
              <SegmentedControl label="Density" value={state.density} options={densityOptions} onChange={(value) => set('density', value)} />
            </SettingsRow>
            <SettingsRow label="Text size" description="Increases Lumen interface text while websites keep their own type.">
              <SegmentedControl
                label="Text size"
                value={state.textSize ?? 'default'}
                options={textSizeOptions}
                onChange={(value) => set('textSize', value)}
              />
            </SettingsRow>
            <SettingsRow label="Translucent Lumen" description="Background blur remains compositor-managed.">
              <Switch checked={!!state.transparency} onChange={(value) => set('transparency', value)} label="Translucent Lumen" />
            </SettingsRow>
            <SettingsRow label="Rounded corners" description="Rounds all four outer window corners.">
              <Switch checked={roundedCorners} onChange={(value) => set('roundedCorners', value)} label="Rounded corners" />
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="startup">
          <h2>Startup</h2>
          <div className="settings-card">
            <SettingsRow label="When Lumen starts" description="Choose whether to restore your previous browsing session or start at the home page.">
              <SegmentedControl label="Startup page" value={(state.restoreTabs ?? true) ? 'restore' : 'home'} options={startupOptions} onChange={(value) => set('restoreTabs', value === 'restore')} />
            </SettingsRow>
            <SettingsRow label="Save this session" description="Store the current tabs, groups, and pinned state under a name.">
              <TextField aria-label="Session name" value={sessionName} onChange={(event) => setSessionName(event.target.value)} placeholder="Name this session" maxLength={40} />
              <Button variant="secondary" disabled={!sessionName.trim()} onClick={() => { bridge.dispatch({ type: 'saveNamedSession', name: sessionName.trim() }); setSessionName(''); }}>Save</Button>
            </SettingsRow>
            {(state.namedSessions ?? []).map((session) => <SettingsRow key={session.name} label={session.name} description={`${session.tabs.length} tabs`}>
              <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'restoreNamedSession', name: session.name })}>Restore</Button>
              <Button variant="ghost" onClick={() => bridge.dispatch({ type: 'deleteNamedSession', name: session.name })}>Delete</Button>
            </SettingsRow>)}
          </div>
        </section>

        <section className="settings-section" id="import-export">
          <h2>Import and export</h2>
          <div className="settings-card">
            <SettingsRow label="Browser settings" description="Move appearance, layout, startup, and search preferences between Lumen profiles.">
              <input ref={settingsFile} type="file" accept="application/json,.json" hidden onChange={importSettings} />
              <Button variant="secondary" onClick={() => settingsFile.current?.click()}>Import settings</Button>
              <Button variant="secondary" onClick={exportSettings}>Export settings</Button>
            </SettingsRow>
            <SettingsRow label="Bookmarks" description="Import or export in JSON and browser bookmark HTML formats.">
              <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'openBookmarks' })}>Manage bookmarks</Button>
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="home-page">
          <h2>Home page</h2>
          <div className="settings-card">
            <SettingsRow label="Favourites" description="Pinned bookmarks on the home page (bottom-left on hover).">
              <SegmentedControl
                label="Favourites"
                value={favoritesMode}
                options={homeDisplayOptions}
                onChange={(value) => set('homeFavoritesMode', value)}
              />
            </SettingsRow>
            <SettingsRow label="History" description="Recently visited sites on the home page (bottom-right on hover).">
              <SegmentedControl
                label="History"
                value={historyMode}
                options={homeDisplayOptions}
                onChange={(value) => set('homeHistoryMode', value)}
              />
            </SettingsRow>
            <SettingsRow label="Wallpaper" description="Includes royalty-free wallpapers or your own image." stacked>
              <div className="wallpaper-picker">
                <div className="wallpaper-grid" role="radiogroup" aria-label="Home page wallpaper">
                  <button
                    type="button"
                    role="radio"
                    aria-checked={currentWallpaper === ''}
                    className={`wallpaper-tile wallpaper-none${currentWallpaper === '' ? ' active' : ''}`}
                    onClick={() => set('homeWallpaper', '')}
                  >
                    <span className="wallpaper-none-preview" />
                    <span className="wallpaper-label">Default</span>
                    {currentWallpaper === '' ? <span className="wallpaper-check"><Icon as={Check} size="xs" /></span> : null}
                  </button>
                  {builtInWallpapers.map((wp) => {
                    const selected = currentWallpaper === wp.value;
                    return (
                      <button
                        key={wp.value}
                        type="button"
                        role="radio"
                        aria-checked={selected}
                        className={`wallpaper-tile${selected ? ' active' : ''}`}
                        onClick={() => set('homeWallpaper', wp.value)}
                      >
                        <img src={wp.src} alt={wp.label} className="wallpaper-thumb" loading="lazy" />
                        <span className="wallpaper-label">{wp.label}</span>
                        {selected ? <span className="wallpaper-check"><Icon as={Check} size="xs" /></span> : null}
                      </button>
                    );
                  })}
                  {customWallpapers.map((name) => {
                    const value = `custom:${name}`;
                    const selected = currentWallpaper === value;
                    return (
                      <div key={value} className={`wallpaper-custom-slot${selected ? ' active' : ''}`}>
                        <button
                          type="button"
                          role="radio"
                          aria-checked={selected}
                          className={`wallpaper-tile${selected ? ' active' : ''}`}
                          onClick={() => set('homeWallpaper', value)}
                        >
                          <img src={`custom-wallpapers/${name}`} alt="Custom wallpaper" className="wallpaper-thumb" loading="lazy" />
                          <span className="wallpaper-label">Custom</span>
                          {selected ? <span className="wallpaper-check"><Icon as={Check} size="xs" /></span> : null}
                        </button>
                        <button
                          type="button"
                          className="wallpaper-remove"
                          aria-label={`Remove ${name}`}
                          title="Remove custom wallpaper"
                          onClick={() => bridge.dispatch({ type: 'removeCustomWallpaper', name })}
                        >
                          <Icon as={X} size="xs" />
                        </button>
                      </div>
                    );
                  })}
                  <button
                    type="button"
                    className="wallpaper-tile wallpaper-add"
                    onClick={() => bridge.dispatch({ type: 'chooseWallpaper' })}
                  >
                    <Icon as={Plus} size="md" />
                    <span className="wallpaper-label">Add image…</span>
                  </button>
                </div>
              </div>
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="search">
          <h2>Search</h2>
          <div className="settings-card">
            <SettingsRow label="Search engine" description="Used when searching directly from the address bar.">
              <Picker
                label="Search engine"
                value={isCustomSearch ? 'custom' : currentProvider}
                options={searchEngineOptions}
                onChange={(value) => {
                  if (value === 'custom') {
                    setCustomSearchEnabled(true);
                    requestAnimationFrame(() => customInputRef.current?.focus());
                  } else {
                    setCustomSearchEnabled(false);
                    set('searchProvider', value);
                  }
                }}
              />
            </SettingsRow>
            <SettingsRow
              label="Custom search URL"
              description={isCustomSearch ? 'Optional template containing {query}.' : 'Select Custom above to enter a search URL template.'}
            >
              <form
                className="engine-custom-form"
                onSubmit={(event) => {
                  event.preventDefault();
                  applyCustomProvider();
                }}
              >
                <TextField
                  inputRef={customInputRef}
                  disabled={!isCustomSearch}
                  value={customProvider}
                  onChange={(event) => setCustomProvider(event.target.value)}
                  onBlur={applyCustomProvider}
                  aria-label="Custom search URL"
                  placeholder="https://example.com/search?q={query}"
                  leading={<SearchEngineIcon provider={isCustomSearch ? customProvider : currentProvider} />}
                  containerClassName="engine-custom-field"
                />
              </form>
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="tabs">
          <h2>Tabs</h2>
          <div className="settings-card">
            <SettingsRow label="Tab layout" description="Sidebar shows full titles; compact collapses the sidebar to icons.">
              <SegmentedControl label="Tab layout" value={state.layout} options={layoutOptions} onChange={(value) => set('layout', value)} />
            </SettingsRow>
            <SettingsRow label="Recently closed tabs" description="Reopen the last closed tab, including its pinned and grouped state.">
              <Button variant="secondary" disabled={!state.recentlyClosedCount} onClick={() => bridge.dispatch({ type: 'restoreClosedTab' })}>Restore tab</Button>
            </SettingsRow>
            <SettingsRow label="Sidebar position">
              <SegmentedControl label="Sidebar position" value={state.sidebarSide} options={sideOptions} onChange={(value) => set('sidebarSide', value)} />
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="sidebar">
          <h2>Sidebar</h2>
          <div className="settings-card">
            <SettingsRow label="Minimal Lumen" description="Hides the sidebar and address bar. Hover the window edge to reveal them.">
              <Switch checked={!!state.minimalChrome} onChange={(value) => set('minimalChrome', value)} label="Minimal Lumen" />
            </SettingsRow>
            <SettingsRow label="Sidebar width" description="Width of the expanded sidebar.">
              <Stepper
                label="Sidebar width"
                min={180}
                max={360}
                step={20}
                value={state.sidebarWidth ?? 240}
                onChange={(value) => set('sidebarWidth', value)}
                format={(value) => `${value}px`}
              />
            </SettingsRow>
            <SettingsRow label="Collapsed rail width" description="Width of the sidebar when collapsed.">
              <Stepper label="Collapsed rail width" min={28} max={64} step={4}
                value={state.sidebarCollapsedWidth ?? 36}
                onChange={(value) => set('sidebarCollapsedWidth', value)}
                format={(value) => `${value}px`} />
            </SettingsRow>
            <SettingsRow label="Expand collapsed sidebar on hover" description="Reveals the sidebar temporarily while the rail is collapsed.">
              <Switch checked={!!state.sidebarHover} onChange={(value) => set('sidebarHover', value)} label="Expand collapsed sidebar on hover" />
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="privacy">
          <h2>Privacy</h2>
          <div className="settings-card">
            <SettingsRow label="Tracking protection">
              <span className="settings-value"><Icon as={ShieldCheck} size="sm" /> Active</span>
            </SettingsRow>
            <SettingsRow label="Memory saver">
              <span className="settings-value">Opt-in</span>
            </SettingsRow>
          </div>
        </section>

        <section className="settings-section" id="keyboard">
          <h2>Keyboard shortcuts</h2>
          <div className="settings-card">
            <SettingsRow label="Find a shortcut" description="Focus a shortcut field to record a new key combination.">
              <TextField aria-label="Search keyboard shortcuts" placeholder="Search shortcuts" value={shortcutSearch} onChange={(event) => setShortcutSearch(event.target.value)} />
            </SettingsRow>
            {keyboardShortcutRows.filter(([, label]) => label.toLowerCase().includes(shortcutSearch.toLowerCase())).map(([key, label, fallback]) => {
              const prefKey = `shortcut${key[0].toUpperCase()}${key.slice(1)}`;
              return <SettingsRow key={key} label={label} description="Use Ctrl or Alt with a key.">
                <ShortcutRecorder label={`${label} shortcut`} value={state.keyboardShortcuts?.[key] ?? fallback} onChange={(value) => set(prefKey, value)} />
              </SettingsRow>;
            })}
          </div>
        </section>

        <section className="settings-section" id="accessibility">
          <h2>Accessibility</h2>
          <div className="settings-card">
            <SettingsRow label="Reduce interface motion" description="Limit transitions and animated interface movement.">
              <Switch checked={!!state.reduceMotion} onChange={(value) => set('reduceMotion', value)} label="Reduce interface motion" />
            </SettingsRow>
            <SettingsRow label="Increase interface contrast" description="Strengthen text and control boundaries across Lumen.">
              <Switch checked={!!state.highContrast} onChange={(value) => set('highContrast', value)} label="Increase interface contrast" />
            </SettingsRow>
            <SettingsRow label="Clear keyboard focus" description="Add a stronger outline to the control reached by keyboard.">
              <Switch checked={!!state.strongFocus} onChange={(value) => set('strongFocus', value)} label="Clear keyboard focus" />
            </SettingsRow>
            {(['left', 'right', 'up', 'down'] as const).map((direction) => {
              const key = `gesture${direction[0].toUpperCase()}${direction.slice(1)}`;
              return <SettingsRow key={direction} label={`${direction[0].toUpperCase()}${direction.slice(1)} gesture`} description="Trackpad swipe or right-button drag.">
                <Picker label={`${direction} gesture`} value={state.gestures?.[direction] ?? 'none'} options={gestureActionOptions} onChange={(value) => set(key, value)} />
              </SettingsRow>;
            })}
          </div>
        </section>

        <p className="settings-note">Background blur depends on compositor support.</p>
        <Button variant="secondary" className="settings-reset" onClick={reset}>Restore appearance defaults</Button>
          </div>
        </div>
      </div>
    </div>
  );
}

function ToolbarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const active = state.tabs.find((tab) => tab.active) ?? state.tabs[0];
  const [value, setValue] = useState(active.url);
  const [revealed, setRevealed] = useState(false);
  const [editing, setEditing] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const editingAddress = useRef(false);
  const selectAfterValueCommit = useRef(false);
  const lastActiveTabId = useRef(active.id);
  const activeEngine = matchSearchEngine(state.searchProvider);
  const submit = () => {
    const command = addressSubmission(value);
    if (!command) return;
    bridge.dispatch(command);
    inputRef.current?.blur();
  };
  useEffect(() => {
    const switchedTabs = lastActiveTabId.current !== active.id;
    lastActiveTabId.current = active.id;
    if (switchedTabs || !editingAddress.current) setValue(active.url);
  }, [active.id, active.url]);
  useLayoutEffect(() => {
    if (selectAfterValueCommit.current) {
      inputRef.current?.select();
      selectAfterValueCommit.current = false;
    }
  }, [value]);
  useEffect(() => {
    const trustedWindow = window as Window & { __lumenFocusAddress?: () => void };
    const focusAddress = () => {
      const input = inputRef.current;
      if (!input) return;
      editingAddress.current = true;
      setEditing(true);
      if (input.value !== active.url) {
        selectAfterValueCommit.current = true;
        setValue(active.url);
      }
      input.focus();
      if (!selectAfterValueCommit.current) input.select();
    };
    trustedWindow.__lumenFocusAddress = focusAddress;
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'l') {
        event.preventDefault();
        focusAddress();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
      if (trustedWindow.__lumenFocusAddress === focusAddress) delete trustedWindow.__lumenFocusAddress;
    };
  }, [active.url]);
  const classes = shellClasses(
    state,
    `native-toolbar${state.minimalChrome ? ' address-auto-hide' : ''}${state.transparency ? ' translucent' : ''}${revealed || state.toolbarRevealed ? ' revealed' : ''}`,
  );
  return (
    <div
      className={classes}
      style={shellStyle(state)}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        const target = event.target as HTMLElement | null;
        if (target?.closest('button, input, a, [role="button"]')) return;
        bridge.dispatch({ type: 'windowDrag' });
      }}
      onPointerEnter={() => {
        setRevealed(true);
        bridge.dispatch({ type: 'setChromeHover', area: 'toolbar', hovered: true });
      }}
      onPointerLeave={() => {
        setRevealed(false);
        bridge.dispatch({ type: 'setChromeHover', area: 'toolbar', hovered: false });
      }}
    >
      <div className="window-controls-box" role="group" aria-label="Window controls">
        <IconButton label="Close window" variant="toolbar" className="window-control-button" onClick={() => bridge.dispatch({ type: 'windowClose' })}>
          <Icon as={X} size="sm" />
        </IconButton>
        <IconButton label="Minimize" variant="toolbar" className="window-control-button" onClick={() => bridge.dispatch({ type: 'windowMinimize' })}>
          <Icon as={Minus} size="sm" />
        </IconButton>
        <IconButton label="Maximize or restore" variant="toolbar" className="window-control-button" onClick={() => bridge.dispatch({ type: 'windowMaximize' })}>
          <Icon as={Square} size="xs" />
        </IconButton>
      </div>
      <div className="toolbar-nav" role="group" aria-label="Navigation">
        <IconButton label="Back" variant="toolbar" disabled={!state.canBack} onClick={() => bridge.dispatch({ type: 'back', id: active.id })}>
          <Icon as={ChevronLeft} />
        </IconButton>
        <IconButton label="Forward" variant="toolbar" disabled={!state.canForward} onClick={() => bridge.dispatch({ type: 'forward', id: active.id })}>
          <Icon as={ChevronRight} />
        </IconButton>
        <IconButton
          label={state.isLoading ? 'Stop' : 'Reload'}
          variant="toolbar"
          onClick={() => bridge.dispatch({ type: state.isLoading ? 'stop' : 'reload', id: active.id } as never)}
        >
          {state.isLoading ? <Icon as={X} /> : <Icon as={RotateCw} />}
        </IconButton>
      </div>
      <form
        className="toolbar-address"
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
      >
        <TextField
          inputRef={inputRef}
          value={value}
          onChange={(event) => setValue(event.target.value)}
          onFocus={() => {
            editingAddress.current = true;
      setEditing(true);
            setEditing(true);
            bridge.dispatch({ type: 'setChromeFocus', focused: true });
          }}
          onBlur={() => {
            editingAddress.current = false;
            setEditing(false);
            setValue(active.url);
            bridge.dispatch({ type: 'setChromeFocus', focused: false });
          }}
          onKeyDown={(event) => {
            if (event.key === 'Escape') {
              event.preventDefault();
              inputRef.current?.blur();
              bridge.dispatch({ type: 'focusPage' });
            }
          }}
          aria-label="Address and search"
          placeholder={`Search with ${activeEngine?.name ?? 'search engine'} or enter address`}
          leading={editing && looksLikeSearchQuery(value) ? <SearchEngineIcon provider={state.searchProvider} /> : <Icon as={Lock} size="sm" />}
          containerClassName="omnibox"
        />
      </form>
      <IconButton label="Main menu" variant="toolbar" onClick={() => bridge.dispatch({ type: 'openMenu' })}>
        <Icon as={Ellipsis} />
      </IconButton>
    </div>
  );
}

function faviconSeed(host: string): number {
  return Array.from(host).reduce((hash, char) => (hash * 31 + char.charCodeAt(0)) % 360, 0);
}

function TabFavicon({ tab }: { tab: BrowserTab }) {
  if (tab.url.startsWith('lumen://settings')) return <Icon as={Settings} size="xs" />;
  if (tab.url.startsWith('lumen://home')) return <Icon as={Compass} size="xs" />;
  if (tab.faviconDataUrl) return <img src={tab.faviconDataUrl} alt="" />;
  let host = '';
  try { host = new URL(tab.url).hostname.replace(/^www\./, ''); } catch { /* local page */ }
  if (!host) return <Icon as={Globe} size="xs" />;
  return <span className="favicon-fallback" style={{ '--favicon-seed': faviconSeed(host) } as CSSProperties} aria-hidden="true">{host[0].toUpperCase()}</span>;
}

function TabItem({ tab, bridge, onActivate, onClose }: { tab: BrowserTab; bridge: BrowserBridge; onActivate: () => void; onClose: () => void }) {
  const [menuOpen, setMenuOpen] = useState(false);
  const [groupEntryOpen, setGroupEntryOpen] = useState(false);
  const [groupName, setGroupName] = useState(tab.group ?? '');
  const [menuStyle, setMenuStyle] = useState<CSSProperties>({});
  const itemRef = useRef<HTMLDivElement>(null);
  const menuTriggerRef = useRef<HTMLButtonElement>(null);
  const wasActiveRef = useRef(!!tab.active);
  useEffect(() => {
    if (activeTabJustBecameInactive(wasActiveRef.current, !!tab.active)) {
      setMenuOpen(false);
      setGroupEntryOpen(false);
    }
    wasActiveRef.current = !!tab.active;
  }, [tab.active]);
  useEffect(() => {
    if (!menuOpen) return;
    const dismiss = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        setMenuOpen(false);
        setGroupEntryOpen(false);
        menuTriggerRef.current?.focus();
      }
    };
    const outside = (event: PointerEvent) => {
      if (!itemRef.current?.contains(event.target as Node)) {
        setMenuOpen(false);
        setGroupEntryOpen(false);
      }
    };
    const resize = () => {
      setMenuOpen(false);
      setGroupEntryOpen(false);
    };
    window.addEventListener('keydown', dismiss);
    window.addEventListener('pointerdown', outside);
    window.addEventListener('resize', resize);
    return () => {
      window.removeEventListener('keydown', dismiss);
      window.removeEventListener('pointerdown', outside);
      window.removeEventListener('resize', resize);
    };
  }, [menuOpen]);
  const saveGroup = () => {
    bridge.dispatch({ type: 'setTabGroup', id: tab.id, name: groupName.trim() || null });
    setMenuOpen(false);
    setGroupEntryOpen(false);
  };
  return (
    <div className={`tab-item ${tab.active ? 'active' : ''} ${tab.status ?? ''}`} ref={itemRef}>
      <button className="tab-main" onClick={onActivate} title={tab.title} aria-label={tab.title}>
        <span className="favicon"><TabFavicon tab={tab} /></span>
        <span className="tab-title">{tab.title}</span>
        {tab.pinned ? <span className="pin-marker" aria-label="Pinned">•</span> : null}
        {tab.status === 'audio' ? <Icon as={AudioLines} size="xs" /> : null}
        {tab.status === 'unread' ? <i className="unread-dot" /> : null}
      </button>
      <IconButton
        ref={menuTriggerRef}
        label={`Tab actions for ${tab.title}`}
        title="Tab actions"
        size="sm"
        className="tab-menu-trigger"
        aria-expanded={menuOpen}
        onClick={() => {
          if (menuOpen) {
            setMenuOpen(false);
            setGroupEntryOpen(false);
            return;
          }
          const rect = itemRef.current?.getBoundingClientRect();
          if (rect) {
            const height = tab.group ? 112 : 80;
            const below = rect.bottom + height + 4 <= window.innerHeight;
            setMenuStyle({
              position: 'fixed',
              top: below ? rect.bottom + 4 : Math.max(4, rect.top - height - 4),
              right: Math.max(4, window.innerWidth - rect.right),
            });
          }
          setMenuOpen(true);
        }}
      >
        <Icon as={Ellipsis} size="sm" />
      </IconButton>
      <IconButton label={`Close ${tab.title}`} title={`Close ${tab.title}`} size="sm" className="tab-close" onClick={onClose}>
        <Icon as={X} size="xs" />
      </IconButton>
      {menuOpen ? (
        <Popover label={`Actions for ${tab.title}`} className="tab-context-menu" style={menuStyle}>
          <MenuItem onSelect={() => { bridge.dispatch({ type: 'togglePinned', id: tab.id }); setMenuOpen(false); setGroupEntryOpen(false); }}>
            {tab.pinned ? 'Unpin tab' : 'Pin tab'}
          </MenuItem>
          <MenuItem onSelect={() => setGroupEntryOpen((open) => !open)}>
            {tab.group ? `Move from ${tab.group}…` : 'Add to group…'}
          </MenuItem>
          {groupEntryOpen ? (
            <form className="group-entry" onSubmit={(event) => { event.preventDefault(); saveGroup(); }}>
              <TextField
                autoFocus
                aria-label="Tab group name"
                maxLength={32}
                value={groupName}
                onChange={(event) => setGroupName(event.target.value)}
                placeholder="Group name"
                containerClassName="group-entry-field"
              />
              <Button type="submit" variant="primary">Save</Button>
            </form>
          ) : null}
          {tab.group ? (
            <MenuItem onSelect={() => { bridge.dispatch({ type: 'setTabGroup', id: tab.id, name: null }); setMenuOpen(false); setGroupEntryOpen(false); }}>
              Remove from group
            </MenuItem>
          ) : null}
        </Popover>
      ) : null}
    </div>
  );
}

function CommandPalette({ tabs, query, setQuery, onClose, onActivate, onNewTab }: { tabs: BrowserTab[]; query: string; setQuery: (v: string) => void; onClose: () => void; onActivate: (id: string) => void; onNewTab: () => void }) {
  return (
    <Modal label="Command palette" onClose={onClose} className="ui-modal-palette palette">
      <TextField
        containerClassName="palette-search"
        leading={<Icon as={Search} size="lg" />}
        autoFocus
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder="Search commands and open tabs"
        aria-label="Search commands and open tabs"
      />
      <MenuLabel>Tabs</MenuLabel>
      {tabs.map((tab) => (
        <ListRow key={tab.id} icon={<Icon as={Globe} size="sm" />} title={tab.title} meta={tab.host} trailing={<kbd className="ui-kbd">↵</kbd>} onClick={() => onActivate(tab.id)} />
      ))}
      <MenuLabel>Actions</MenuLabel>
      <ListRow icon={<Icon as={Plus} size="sm" />} title="New tab" trailing={<kbd className="ui-kbd">Ctrl T</kbd>} onClick={onNewTab} />
      <ListRow icon={<Icon as={LayoutPanelLeft} size="sm" />} title="Toggle split view" onClick={onClose} />
    </Modal>
  );
}

function DownloadsPill({ state }: { state: BrowserState }) {
  const download = state.downloads[0];
  return (
    <div className="downloads-pill">
      <div className="progress-ring" style={{ '--progress': `${(download.progress ?? 0) * 360}deg` } as CSSProperties}>
        <Icon as={Download} size="sm" />
      </div>
      <div>
        <b>{download.name}</b>
        <small>{download.bytes} · {Math.round((download.progress ?? 0) * 100)}%</small>
      </div>
      <IconButton label="Dismiss download" size="sm">
        <Icon as={X} size="xs" />
      </IconButton>
    </div>
  );
}
