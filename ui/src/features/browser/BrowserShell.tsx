import { useEffect, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight, Command, Download, Ellipsis, Globe, Lock, PanelLeftClose, PanelLeftOpen, Plus, RotateCw, Route, Search, Settings, ShieldCheck, X } from 'lucide-react';
import type { BrowserBridge, BrowserState } from '../../types';
import { addressSubmission } from '../../addressSubmission';
import { TabItem } from './TabItem';
import { CommandPalette, DownloadsPill } from './BrowserOverlays';
import { shellClasses, shellStyle } from './shellStyle';
import { SidebarChrome } from './SidebarChrome';
import { ToolbarChrome } from './ToolbarChrome';
import { SettingsChrome } from '../settings/SettingsChrome';
import { PagePanel } from '../pages/PagePanel';
import { Button, Icon, IconButton, ListRow, MenuItem, MenuLabel, Popover, TextField } from '../../ui';

function matchesShortcut(event: KeyboardEvent, shortcut: string | undefined, fallback: string) {
  const modifiers = [
    event.ctrlKey || event.metaKey ? 'Ctrl' : '',
    event.altKey ? 'Alt' : '',
    event.shiftKey ? 'Shift' : '',
  ].filter(Boolean);
  const pressed = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [...modifiers, pressed].join('+').toLowerCase() === (shortcut || fallback).toLowerCase();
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
