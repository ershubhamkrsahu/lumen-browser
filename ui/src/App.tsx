import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import type { CSSProperties } from 'react';
import { ArrowLeft, ArrowRight, AudioLines, Command, Download, Ellipsis, Globe2, History, LayoutPanelLeft, LoaderCircle, LockKeyhole, Menu, MonitorDown, PanelLeftClose, PanelLeftOpen, Plus, RotateCw, Search, Settings2, ShieldCheck, Sparkles, X } from 'lucide-react';
import type { BrowserBridge, BrowserState, BrowserTab } from './types';
import { activeTabJustBecameInactive } from './tabMenuState';
import './styles.css';

export function BrowserShell({ bridge }: { bridge: BrowserBridge }) {
  const [state, setState] = useState<BrowserState | null>(null);
  const [omnibox, setOmnibox] = useState('');
  const [focused, setFocused] = useState(false);
  const [palette, setPalette] = useState(false);
  const [settings, setSettings] = useState(false);
  const [query, setQuery] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  useEffect(() => { bridge.getState().then(setState); return bridge.subscribe(setState); }, [bridge]);
  useEffect(() => { const onKey = (event: KeyboardEvent) => { if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'l') { event.preventDefault(); setFocused(true); inputRef.current?.focus(); inputRef.current?.select(); } if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') { event.preventDefault(); setPalette(true); } if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 't') { event.preventDefault(); bridge.dispatch({ type: 'createTab' }); } if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'w') { event.preventDefault(); if (state?.tabs.length && active) bridge.dispatch({ type: 'closeTab', id: active.id }); } if (event.key === 'Escape') { setPalette(false); setFocused(false); inputRef.current?.blur(); } }; window.addEventListener('keydown', onKey); return () => window.removeEventListener('keydown', onKey); }, [bridge, state]);
  if (!state) return <div className="boot">Starting Lumen shell…</div>;
  const chrome = new URLSearchParams(window.location.search).get('chrome');
  if (chrome === 'sidebar') return <SidebarChrome state={state} bridge={bridge} />;
  if (chrome === 'toolbar') return <ToolbarChrome state={state} bridge={bridge} />;
  if (chrome === 'settings') return <SettingsChrome state={state} bridge={bridge} />;
  const active = state.tabs.find((tab) => tab.active) ?? state.tabs[0];
  const visibleTabs = state.tabs.filter((tab) => tab.workspaceId === state.activeWorkspaceId);
  const submit = () => { const value = omnibox.trim(); if (!value) return; const url = /^(https?:|lumen:|file:)/.test(value) ? value : `https://duckduckgo.com/?q=${encodeURIComponent(value)}`; bridge.dispatch({ type: 'navigate', url }); setFocused(false); inputRef.current?.blur(); };
  const filteredTabs = state.tabs.filter((tab) => `${tab.title} ${tab.host}`.toLowerCase().includes(query.toLowerCase()));
  return <div className={`browser-shell theme-${state.theme} layout-${state.layout} sidebar-${state.sidebarSide}`} style={{ '--accent': state.accent } as CSSProperties}>
    <aside className={`sidebar ${state.sidebarCollapsed ? 'collapsed' : ''}`}>
      <div className="brand"><Sparkles size={16} /><span>Lumen</span><button className="icon-button rail-toggle" onClick={() => bridge.dispatch({ type: 'setPreference', key: 'sidebarCollapsed', value: !state.sidebarCollapsed })} aria-label="Toggle sidebar"><PanelLeftClose size={15} /></button></div>
      <div className="essentials"><div className="section-label">Essentials</div>{['GitHub', 'Mail', 'Docs', 'Localhost'].map((item) => <button className="essential" key={item}><Globe2 size={14} /><span>{item}</span></button>)}</div>
      <div className="tab-list"><div className="section-row"><span className="section-label">{state.workspaces.find((w) => w.id === state.activeWorkspaceId)?.name}</span><button className="icon-button" aria-label="Create tab" onClick={() => bridge.dispatch({ type: 'createTab' })}><Plus size={15} /></button></div>{visibleTabs.map((tab) => <TabItem key={tab.id} tab={tab} bridge={bridge} onActivate={() => bridge.dispatch({ type: 'activateTab', id: tab.id })} onClose={() => bridge.dispatch({ type: 'closeTab', id: tab.id })} />)}</div>
      <div className="sidebar-footer"><button className="workspace"><span className="workspace-dot" />{state.workspaces.find((w) => w.id === state.activeWorkspaceId)?.name}<Ellipsis size={14} /></button><button className="footer-action"><Download size={15} /><span>Downloads</span>{state.downloads.length > 0 && <b>1</b>}</button><button className="footer-action" onClick={() => setSettings(true)}><Settings2 size={15} /><span>Settings</span></button></div>
    </aside>
    <main className="main-pane">
      <header className="toolbar"><div className="window-controls"><button className="traffic close" aria-label="Close window" /><button className="traffic minimize" aria-label="Minimize window" /><button className="traffic maximize" aria-label="Maximize window" /></div><button className="icon-button" aria-label="Back" disabled={!state.canBack} onClick={() => bridge.dispatch({ type: 'back', id: active.id })}><ArrowLeft size={16} /></button><button className="icon-button" aria-label="Forward" disabled={!state.canForward} onClick={() => bridge.dispatch({ type: 'forward', id: active.id })}><ArrowRight size={16} /></button><button className="icon-button" aria-label={state.isLoading ? 'Stop' : 'Reload'} onClick={() => bridge.dispatch({ type: state.isLoading ? 'stop' : 'reload', id: active.id } as never)}>{state.isLoading ? <X size={16} /> : <RotateCw size={16} />}</button><form className={`omnibox ${focused ? 'focused' : ''}`} onSubmit={(event) => { event.preventDefault(); submit(); }}><LockKeyhole size={13} /><input ref={inputRef} value={focused ? omnibox : (active.host || active.url)} onChange={(event) => setOmnibox(event.target.value)} onFocus={() => { setFocused(true); setOmnibox(active.url); }} onBlur={() => setFocused(false)} aria-label="Address and search" placeholder="Search or enter address" /><kbd>⌘L</kbd><ShieldCheck size={14} /></form><button className="icon-button" aria-label="Open command palette" onClick={() => setPalette(true)}><Command size={16} /></button><button className="icon-button" aria-label="Main menu"><Menu size={17} /></button></header>
      {focused && <div className="omnibox-popover"><div className="popover-label">Search Lumen</div><button onMouseDown={(event) => event.preventDefault()} onClick={submit}><Search size={15} />Search or open <span>{omnibox || 'a URL'}</span><kbd>Enter</kbd></button><div className="popover-label">Open tabs</div>{state.tabs.slice(0, 4).map((tab) => <button key={tab.id} onMouseDown={(event) => event.preventDefault()} onClick={() => { bridge.dispatch({ type: 'activateTab', id: tab.id }); setFocused(false); }}><Globe2 size={14} />{tab.title}<small>{tab.host}</small></button>)}</div>}
      <div className="viewport-frame"><div className="page-ghost"><div className="page-topline"><span><LockKeyhole size={12} />{active.host}</span><span>{state.engine.sandbox ? 'Sandboxed renderer' : 'Engine protection unavailable'}</span></div><h1>{active.title}</h1><p>WebKitGTK page viewport · {state.engine.memoryMiB ? `${state.engine.memoryMiB} MiB shell estimate` : 'memory unavailable'}</p><div className="page-line" /><div className="page-line short" /></div></div>
      {state.downloads.length > 0 && <DownloadsPill state={state} />}
    </main>
    {palette && <CommandPalette tabs={filteredTabs} query={query} setQuery={setQuery} onClose={() => setPalette(false)} onActivate={(id) => { bridge.dispatch({ type: 'activateTab', id }); setPalette(false); }} onNewTab={() => { bridge.dispatch({ type: 'createTab' }); setPalette(false); }} />}
    {settings && <SettingsModal state={state} bridge={bridge} onClose={() => setSettings(false)} />}
  </div>;
}

function SidebarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const tabs = state.tabs.filter((tab) => tab.workspaceId === state.activeWorkspaceId);
  const [collapsedGroups, setCollapsedGroups] = useState<string[]>([]);
  const shellClass = `native-sidebar theme-${state.theme} density-${state.density}${state.transparency ? ' translucent' : ''}`;
  const workspace = state.workspaces.find((w) => w.id === state.activeWorkspaceId)?.name ?? 'Research';
  const renderTab = (tab: BrowserTab) => <TabItem key={tab.id} tab={tab} bridge={bridge} onActivate={() => bridge.dispatch({ type: 'activateTab', id: tab.id })} onClose={() => bridge.dispatch({ type: 'closeTab', id: tab.id })} />;
  const pinnedTabs = tabs.filter((tab) => tab.pinned);
  const plainTabs = tabs.filter((tab) => !tab.pinned && !tab.group);
  const groups = [...new Set(tabs.filter((tab) => !tab.pinned && tab.group).map((tab) => tab.group!))];
  return <div className={shellClass} style={{ '--accent': state.accent } as CSSProperties}>
    <div className="sidebar-heading"><span>{workspace}</span><button className="icon-button" aria-label="New tab" title="New tab" onClick={() => bridge.dispatch({ type: 'createTab' })}><Plus size={15} /></button><button className="icon-button" aria-label="Collapse sidebar" title="Collapse sidebar" onClick={() => bridge.dispatch({ type: 'setPreference', key: 'sidebarCollapsed', value: !state.sidebarCollapsed })}><PanelLeftClose size={15} /></button></div>
    <div className="tab-list">
      {pinnedTabs.length > 0 && <div className="tab-group-heading pinned-heading">Pinned</div>}{pinnedTabs.map(renderTab)}
      {plainTabs.map(renderTab)}
      {groups.map((group) => <section className="tab-group" key={group}>
        <button className="tab-group-heading" aria-expanded={!collapsedGroups.includes(group)} onClick={() => setCollapsedGroups((items) => items.includes(group) ? items.filter((item) => item !== group) : [...items, group])}><span>{collapsedGroups.includes(group) ? '▸' : '▾'}</span>{group}</button>
        {!collapsedGroups.includes(group) && tabs.filter((tab) => !tab.pinned && tab.group === group).map(renderTab)}
      </section>)}
    </div>
    {state.downloads.length > 0 && <button className="footer-action" onClick={() => bridge.dispatch({ type: 'openDownloads' })}><Download size={15} /><span>Downloads</span><b>{state.downloads.filter((item) => item.status === 'downloading').length || state.downloads.length}</b></button>}
  </div>;
}

function PreferenceRow({ label, children }: { label: string; children: ReactNode }) { return <div className="native-preference"><span>{label}</span>{children}</div>; }

function SettingsChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  useEffect(() => { const onKey = (event: KeyboardEvent) => { if (event.key === 'Escape') { event.preventDefault(); bridge.dispatch({ type: 'closeSettings' }); } }; window.addEventListener('keydown', onKey); return () => window.removeEventListener('keydown', onKey); }, [bridge]);
  const set = (key: string, value: string | number | boolean) => bridge.dispatch({ type: 'setPreference', key, value });
  return <div className={`settings-page theme-${state.theme}`} style={{ '--accent': state.accent } as CSSProperties}>
    <div className="settings-content"><div className="settings-page-heading"><button className="icon-button" aria-label="Close Settings" onClick={() => bridge.dispatch({ type: 'closeSettings' })}><ArrowLeft size={16} /></button><div><span className="eyebrow">Lumen</span><h1>Settings</h1><p>Browser chrome preferences. Websites keep their own colors.</p></div></div>
      <section className="settings-section"><h2>Appearance</h2><PreferenceRow label="Theme"><div className="native-segmented">{(['system', 'light', 'dark'] as const).map((theme) => <button className={state.theme === theme ? 'selected' : ''} key={theme} onClick={() => set('theme', theme)}>{theme}</button>)}</div></PreferenceRow><PreferenceRow label="Accent"><div className="native-swatches">{[['#6366F1', 'Indigo'], ['#10B981', 'Emerald'], ['#F59E0B', 'Amber'], ['#F43F5E', 'Rose'], ['#6B7280', 'Monochrome']].map(([accent, label]) => <button title={label} aria-label={label} className={state.accent === accent ? 'selected' : ''} style={{ '--swatch': accent } as CSSProperties} key={accent} onClick={() => set('accent', accent)} />)}</div></PreferenceRow><PreferenceRow label="Density"><div className="native-segmented"><button className={state.density === 'comfortable' ? 'selected' : ''} onClick={() => set('density', 'comfortable')}>Comfortable</button><button className={state.density === 'compact' ? 'selected' : ''} onClick={() => set('density', 'compact')}>Compact</button></div></PreferenceRow></section>
      <section className="settings-section"><h2>Tabs</h2><PreferenceRow label="Tab layout"><div className="native-segmented"><button className={state.layout === 'vertical' ? 'selected' : ''} onClick={() => set('layout', 'vertical')}>Sidebar</button><button className={state.layout === 'compact' ? 'selected' : ''} onClick={() => set('layout', 'compact')}>Compact</button></div></PreferenceRow><PreferenceRow label="Sidebar position"><div className="native-segmented"><button className={state.sidebarSide === 'left' ? 'selected' : ''} onClick={() => set('sidebarSide', 'left')}>Left</button><button className={state.sidebarSide === 'right' ? 'selected' : ''} onClick={() => set('sidebarSide', 'right')}>Right</button></div></PreferenceRow></section>
      <section className="settings-section"><h2>Privacy</h2><PreferenceRow label="Tracking protection"><span className="settings-value"><ShieldCheck size={14} /> Active</span></PreferenceRow><PreferenceRow label="Memory saver"><span className="settings-value">Opt-in</span></PreferenceRow></section>
      <PreferenceRow label="Sidebar width"><input aria-label="Sidebar width" type="range" min="180" max="360" step="10" value={state.sidebarWidth ?? 240} onChange={event => set('sidebarWidth', Number(event.target.value))} /><span>{state.sidebarWidth ?? 240}px</span></PreferenceRow>
      <PreferenceRow label="Expand collapsed sidebar on hover"><input type="checkbox" aria-label="Expand collapsed sidebar on hover" checked={!!state.sidebarHover} onChange={event => set('sidebarHover', event.target.checked)} /></PreferenceRow>
      <PreferenceRow label="Hide address bar until hover"><input type="checkbox" aria-label="Hide address bar until hover" checked={!!state.addressHover} onChange={event => set('addressHover', event.target.checked)} /></PreferenceRow>
      <PreferenceRow label="Translucent browser chrome"><input type="checkbox" aria-label="Translucent browser chrome" checked={!!state.transparency} onChange={event => set('transparency', event.target.checked)} /></PreferenceRow>
      <p className="settings-note">Translucency applies to browser chrome. Background blur is controlled by the compositor and may not be available.</p>
      <button className="native-reset" onClick={() => { set('theme', 'system'); set('accent', '#6366F1'); set('density', 'comfortable'); set('layout', 'vertical'); set('sidebarSide', 'left'); set('sidebarCollapsed', false); set('sidebarHover', false); set('sidebarWidth', 240); set('addressHover', false); set('transparency', false); }}>Restore appearance defaults</button>
    </div></div>;
}

function ToolbarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const active = state.tabs.find((tab) => tab.active) ?? state.tabs[0];
  const [value, setValue] = useState(active.url);
  const inputRef = useRef<HTMLInputElement>(null);
  const editingAddress = useRef(false);
  const selectAfterValueCommit = useRef(false);
  const lastActiveTabId = useRef(active.id);
  const submit = () => { const raw = value.trim(); if (!raw) return; const url = /^(https?:|lumen:|file:)/.test(raw) ? raw : `https://duckduckgo.com/?q=${encodeURIComponent(raw)}`; bridge.dispatch({ type: 'navigate', url }); inputRef.current?.blur(); };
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
  const classes = `native-toolbar theme-${state.theme}${state.addressHover ? ' address-auto-hide' : ''}${state.transparency ? ' translucent' : ''}`;
  return <div className={classes} style={{ '--accent': state.accent } as CSSProperties}><button className="icon-button" aria-label="Back" title="Back" disabled={!state.canBack} onClick={() => bridge.dispatch({ type: 'back', id: active.id })}><ArrowLeft size={16} /></button><button className="icon-button" aria-label="Forward" title="Forward" disabled={!state.canForward} onClick={() => bridge.dispatch({ type: 'forward', id: active.id })}><ArrowRight size={16} /></button><button className="icon-button" aria-label={state.isLoading ? 'Stop' : 'Reload'} title={state.isLoading ? 'Stop' : 'Reload'} onClick={() => bridge.dispatch({ type: state.isLoading ? 'stop' : 'reload', id: active.id } as never)}>{state.isLoading ? <X size={16} /> : <RotateCw size={16} />}</button><form className="omnibox" onSubmit={(event) => { event.preventDefault(); submit(); }}><LockKeyhole size={13} /><input ref={inputRef} value={value} onChange={(event) => setValue(event.target.value)} onFocus={() => { editingAddress.current = true; bridge.dispatch({ type: 'setChromeFocus', focused: true }); }} onBlur={() => { editingAddress.current = false; setValue(active.url); bridge.dispatch({ type: 'setChromeFocus', focused: false }); }} onKeyDown={(event) => { if (event.key === 'Escape') { event.preventDefault(); inputRef.current?.blur(); bridge.dispatch({ type: 'focusPage' }); } }} aria-label="Address and search" /></form><button className="icon-button" aria-label="Main menu" title="Main menu" onClick={() => bridge.dispatch({ type: 'openMenu' })}><Menu size={17} /></button></div>;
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
    const dismiss = (event: KeyboardEvent) => { if (event.key === 'Escape') { event.preventDefault(); setMenuOpen(false); setGroupEntryOpen(false); menuTriggerRef.current?.focus(); } };
    const outside = (event: PointerEvent) => { if (!itemRef.current?.contains(event.target as Node)) { setMenuOpen(false); setGroupEntryOpen(false); } };
    const resize = () => { setMenuOpen(false); setGroupEntryOpen(false); };
    window.addEventListener('keydown', dismiss);
    window.addEventListener('pointerdown', outside);
    window.addEventListener('resize', resize);
    return () => { window.removeEventListener('keydown', dismiss); window.removeEventListener('pointerdown', outside); window.removeEventListener('resize', resize); };
  }, [menuOpen]);
  const saveGroup = () => {
    bridge.dispatch({ type: 'setTabGroup', id: tab.id, name: groupName.trim() || null });
    setMenuOpen(false);
    setGroupEntryOpen(false);
  };
  return <div className={`tab-item ${tab.active ? 'active' : ''} ${tab.status ?? ''}`} ref={itemRef}>
    <button className="tab-main" onClick={onActivate}><span className="favicon"><Globe2 size={12} /></span><span className="tab-title">{tab.title}</span>{tab.pinned && <span className="pin-marker" aria-label="Pinned">•</span>}{tab.status === 'audio' && <AudioLines size={12} />}{tab.status === 'unread' && <i className="unread-dot" />}</button>
    <button ref={menuTriggerRef} className="tab-menu-trigger" aria-label={`Tab actions for ${tab.title}`} title="Tab actions" aria-expanded={menuOpen} onClick={() => { if (menuOpen) { setMenuOpen(false); setGroupEntryOpen(false); return; } const rect = itemRef.current?.getBoundingClientRect(); if (rect) { const height = tab.group ? 112 : 80; const below = rect.bottom + height + 4 <= window.innerHeight; setMenuStyle({ position: 'fixed', top: below ? rect.bottom + 4 : Math.max(4, rect.top - height - 4), right: Math.max(4, window.innerWidth - rect.right) }); } setMenuOpen(true); }}><Ellipsis size={14} /></button>
    <button className="tab-close" onClick={onClose} aria-label={`Close ${tab.title}`}><X size={13} /></button>
    {menuOpen && <div className="tab-context-menu" role="menu" style={menuStyle}><button role="menuitem" onClick={() => { bridge.dispatch({ type: 'togglePinned', id: tab.id }); setMenuOpen(false); setGroupEntryOpen(false); }}>{tab.pinned ? 'Unpin tab' : 'Pin tab'}</button><button role="menuitem" onClick={() => setGroupEntryOpen((open) => !open)}>{tab.group ? `Move from ${tab.group}…` : 'Add to group…'}</button>{groupEntryOpen && <form className="group-entry" onSubmit={(event) => { event.preventDefault(); saveGroup(); }}><input autoFocus aria-label="Tab group name" maxLength={32} value={groupName} onChange={(event) => setGroupName(event.target.value)} placeholder="Group name" /><button type="submit">Save</button></form>}{tab.group && <button role="menuitem" onClick={() => { bridge.dispatch({ type: 'setTabGroup', id: tab.id, name: null }); setMenuOpen(false); setGroupEntryOpen(false); }}>Remove from group</button>}</div>}
  </div>;
}
function CommandPalette({ tabs, query, setQuery, onClose, onActivate, onNewTab }: { tabs: BrowserTab[]; query: string; setQuery: (v: string) => void; onClose: () => void; onActivate: (id: string) => void; onNewTab: () => void }) { return <div className="backdrop" onMouseDown={onClose}><section className="palette" onMouseDown={(event) => event.stopPropagation()}><div className="palette-search"><Search size={17} /><input autoFocus value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search commands and open tabs" /></div><div className="palette-group">Tabs</div>{tabs.map((tab) => <button className="palette-row" key={tab.id} onClick={() => onActivate(tab.id)}><Globe2 size={15} /><span>{tab.title}</span><small>{tab.host}</small><kbd>↵</kbd></button>)}<div className="palette-group">Actions</div><button className="palette-row" onClick={onNewTab}><Plus size={15} /><span>New tab</span><kbd>⌘T</kbd></button><button className="palette-row" onClick={onClose}><LayoutPanelLeft size={15} /><span>Toggle split view</span></button></section></div>; }
function SettingsModal({ state, bridge, onClose }: { state: BrowserState; bridge: BrowserBridge; onClose: () => void }) { return <div className="backdrop" onMouseDown={onClose}><section className="settings-modal" onMouseDown={(event) => event.stopPropagation()}><div className="modal-heading"><div><span className="eyebrow">Lumen preferences</span><h2>Appearance & behavior</h2></div><button className="icon-button" onClick={onClose} aria-label="Close settings"><X size={17} /></button></div><div className="setting-row"><div><b>Theme</b><small>Applied to browser chrome immediately</small></div><div className="segmented">{(['dark', 'light', 'system'] as const).map((theme) => <button className={state.theme === theme ? 'selected' : ''} key={theme} onClick={() => bridge.dispatch({ type: 'setPreference', key: 'theme', value: theme })}>{theme[0].toUpperCase() + theme.slice(1)}</button>)}</div></div><div className="setting-row"><div><b>Layout</b><small>Choose how tabs and tools are arranged</small></div><div className="segmented">{(['vertical', 'compact'] as const).map((layout) => <button className={state.layout === layout ? 'selected' : ''} key={layout} onClick={() => bridge.dispatch({ type: 'setPreference', key: 'layout', value: layout })}>{layout}</button>)}</div></div><div className="setting-row"><div><b>Tracking protection</b><small>Engine-backed per-site policy</small></div><button className="setting-switch selected"><ShieldCheck size={14} /> Active · {state.engine.trackerCount ?? 'Unavailable'} blocked</button></div><div className="setting-row"><div><b>Memory saver</b><small>Automatic reclaim remains opt-in</small></div><span className="mono">Off by default</span></div></section></div>; }
function DownloadsPill({ state }: { state: BrowserState }) { const download = state.downloads[0]; return <div className="downloads-pill"><div className="progress-ring" style={{ '--progress': `${(download.progress ?? 0) * 360}deg` } as CSSProperties}><Download size={14} /></div><div><b>{download.name}</b><small>{download.bytes} · {Math.round((download.progress ?? 0) * 100)}%</small></div><button className="icon-button" aria-label="Dismiss download"><X size={13} /></button></div>; }
