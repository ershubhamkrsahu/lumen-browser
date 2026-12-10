import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { CSSProperties } from 'react';
import {
  AudioLines,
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
  Sparkles,
  Square,
  X,
} from 'lucide-react';
import type { BrowserBridge, BrowserState, BrowserTab } from './types';
import { activeTabJustBecameInactive } from './tabMenuState';
import { addressSubmission } from './addressSubmission';
import {
  Button,
  ColorPicker,
  Icon,
  IconButton,
  ListRow,
  MenuItem,
  MenuLabel,
  Modal,
  Popover,
  SegmentedControl,
  SettingsRow,
  Slider,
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

const layoutOptions = [
  { value: 'vertical', label: 'Sidebar' },
  { value: 'compact', label: 'Compact' },
] as const;

const sideOptions = [
  { value: 'left', label: 'Left' },
  { value: 'right', label: 'Right' },
] as const;

function shellClasses(state: BrowserState, base: string) {
  return `${base} theme-${state.theme} density-${state.density} text-size-${state.textSize ?? 'default'}${state.minimalChrome ? ' minimal-chrome' : ''}`;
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
  const [settings, setSettings] = useState(false);
  const [query, setQuery] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  useEffect(() => { bridge.getState().then(setState); return bridge.subscribe(setState); }, [bridge]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'l') {
        event.preventDefault();
        setFocused(true);
        inputRef.current?.focus();
        inputRef.current?.select();
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        setPalette(true);
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 't') {
        event.preventDefault();
        bridge.dispatch({ type: 'createTab' });
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'w') {
        event.preventDefault();
        if (state?.tabs.length && active) bridge.dispatch({ type: 'closeTab', id: active.id });
      }
      if (event.key === 'Escape') {
        setPalette(false);
        setFocused(false);
        inputRef.current?.blur();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [bridge, state]);
  if (!state) return <div className="boot">Starting Lumen shell…</div>;
  const chrome = new URLSearchParams(window.location.search).get('chrome');
  if (chrome === 'sidebar') return <SidebarChrome state={state} bridge={bridge} />;
  if (chrome === 'toolbar') return <ToolbarChrome state={state} bridge={bridge} />;
  if (chrome === 'settings') return <SettingsChrome state={state} bridge={bridge} />;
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
          <Icon as={Sparkles} />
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
          <Button variant="ghost" className="footer-action">
            <Icon as={Download} size="sm" />
            <span>Downloads</span>
            {state.downloads.length > 0 ? <b>1</b> : null}
          </Button>
          <Button variant="ghost" className="footer-action" onClick={() => setSettings(true)}>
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
      {settings ? <SettingsModal state={state} bridge={bridge} onClose={() => setSettings(false)} /> : null}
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
      {state.downloads.length > 0 ? (
        <Button variant="ghost" className="footer-action" onClick={() => bridge.dispatch({ type: 'openDownloads' })}>
          <Icon as={Download} size="sm" />
          <span>Downloads</span>
          <b>{state.downloads.filter((item) => item.status === 'downloading').length || state.downloads.length}</b>
        </Button>
      ) : null}
    </div>
  );
}

function SettingsChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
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
  const reset = () => {
    set('theme', 'system');
    set('accent', '#6366F1');
    set('density', 'comfortable');
    set('textSize', 'default');
    set('layout', 'vertical');
    set('sidebarSide', 'left');
    set('sidebarCollapsed', false);
    set('sidebarHover', false);
    set('sidebarWidth', 240);
    set('addressHover', false);
    set('minimalChrome', false);
    set('cornerRadius', 10);
    set('cornerTopLeft', true);
    set('cornerTopRight', true);
    set('cornerBottomLeft', false);
    set('cornerBottomRight', false);
    set('transparency', false);
  };
  return (
    <div className={shellClasses(state, `settings-page${state.minimalChrome ? ' top-flush' : ''}`)} style={shellStyle(state)}>
      <div className="settings-content">
        <div className="settings-page-heading">
          <IconButton label="Close Settings" onClick={() => bridge.dispatch({ type: 'closeSettings' })}>
            <Icon as={ChevronLeft} />
          </IconButton>
          <div>
            <span className="eyebrow">Lumen</span>
            <h1>Settings</h1>
            <p>Browser chrome preferences. Websites keep their own colors.</p>
          </div>
        </div>

        <section className="settings-section">
          <h2>Appearance</h2>
          <SettingsRow label="Theme" description="Applied to browser chrome immediately.">
            <SegmentedControl label="Theme" value={state.theme} options={themeOptions} onChange={(value) => set('theme', value)} />
          </SettingsRow>
          <SettingsRow label="Accent" description="Used for focus, selection and active chrome.">
            <ColorPicker value={state.accent} onChange={(value) => set('accent', value)} />
          </SettingsRow>
          <SettingsRow label="Density" description="Changes row and control height without hiding information.">
            <SegmentedControl label="Density" value={state.density} options={densityOptions} onChange={(value) => set('density', value)} />
          </SettingsRow>
          <SettingsRow label="Text size" description="Increases browser chrome text while websites keep their own type.">
            <SegmentedControl
              label="Text size"
              value={state.textSize ?? 'default'}
              options={textSizeOptions}
              onChange={(value) => set('textSize', value)}
            />
          </SettingsRow>
          <SettingsRow label="Translucent browser chrome" description="Background blur remains compositor-managed.">
            <Switch checked={!!state.transparency} onChange={(value) => set('transparency', value)} label="Translucent browser chrome" />
          </SettingsRow>
          <SettingsRow label="Corner radius" description="Controls how rounded the selected browser corners appear.">
            <Slider label="Corner radius" min={0} max={24} step={1} value={state.cornerRadius ?? 10} onChange={(value) => set('cornerRadius', value)} format={(value) => `${value}px`} />
          </SettingsRow>
          <SettingsRow label="Rounded corners" description="Choose which outer window corners to round.">
            <div className="corner-grid" role="group" aria-label="Rounded corners">
              {[
                { key: 'cornerTopLeft', label: 'Top left', checked: state.cornerTopLeft ?? true },
                { key: 'cornerTopRight', label: 'Top right', checked: state.cornerTopRight ?? true },
                { key: 'cornerBottomLeft', label: 'Bottom left', checked: state.cornerBottomLeft ?? false },
                { key: 'cornerBottomRight', label: 'Bottom right', checked: state.cornerBottomRight ?? false },
              ].map((corner) => (
                <button
                  key={corner.key}
                  type="button"
                  className={`corner-toggle${corner.checked ? ' active' : ''}`}
                  aria-pressed={corner.checked}
                  onClick={() => set(corner.key, !corner.checked)}
                >
                  {corner.label}
                </button>
              ))}
            </div>
          </SettingsRow>
        </section>

        <section className="settings-section">
          <h2>Tabs</h2>
          <SettingsRow label="Tab layout" description="Sidebar shows full titles; compact collapses the sidebar to icons.">
            <SegmentedControl label="Tab layout" value={state.layout} options={layoutOptions} onChange={(value) => set('layout', value)} />
          </SettingsRow>
          <SettingsRow label="Sidebar position">
            <SegmentedControl label="Sidebar position" value={state.sidebarSide} options={sideOptions} onChange={(value) => set('sidebarSide', value)} />
          </SettingsRow>
        </section>

        <section className="settings-section">
          <h2>Sidebar</h2>
          <SettingsRow label="Minimal Lumen" description="Hides the sidebar and address bar. Hover the window edge to reveal them.">
            <Switch checked={!!state.minimalChrome} onChange={(value) => set('minimalChrome', value)} label="Minimal Lumen" />
          </SettingsRow>
          <SettingsRow label="Sidebar width" description="Width of the expanded sidebar.">
            <Slider label="Sidebar width" min={180} max={360} step={10} value={state.sidebarWidth ?? 240} onChange={(value) => set('sidebarWidth', value)} format={(value) => `${value}px`} />
          </SettingsRow>
          <SettingsRow label="Expand collapsed sidebar on hover" description="Reveals the sidebar temporarily while the rail is collapsed.">
            <Switch checked={!!state.sidebarHover} onChange={(value) => set('sidebarHover', value)} label="Expand collapsed sidebar on hover" />
          </SettingsRow>
        </section>

        <section className="settings-section">
          <h2>Privacy</h2>
          <SettingsRow label="Tracking protection">
            <span className="settings-value"><Icon as={ShieldCheck} size="sm" /> Active</span>
          </SettingsRow>
          <SettingsRow label="Memory saver">
            <span className="settings-value">Opt-in</span>
          </SettingsRow>
        </section>

        <p className="settings-note">Translucency applies to browser chrome. Background blur is controlled by the compositor and may not be available.</p>
        <Button variant="secondary" className="settings-reset" onClick={reset}>Restore appearance defaults</Button>
      </div>
    </div>
  );
}

function ToolbarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const active = state.tabs.find((tab) => tab.active) ?? state.tabs[0];
  const [value, setValue] = useState(active.url);
  const [revealed, setRevealed] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const editingAddress = useRef(false);
  const selectAfterValueCommit = useRef(false);
  const lastActiveTabId = useRef(active.id);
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
            bridge.dispatch({ type: 'setChromeFocus', focused: true });
          }}
          onBlur={() => {
            editingAddress.current = false;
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
          leading={<Icon as={Lock} size="sm" />}
          containerClassName="omnibox"
        />
      </form>
      <IconButton label="Main menu" variant="toolbar" onClick={() => bridge.dispatch({ type: 'openMenu' })}>
        <Icon as={Ellipsis} />
      </IconButton>
    </div>
  );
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
      <button className="tab-main" onClick={onActivate}>
        <span className="favicon"><Icon as={Globe} size="xs" /></span>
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

function SettingsModal({ state, bridge, onClose }: { state: BrowserState; bridge: BrowserBridge; onClose: () => void }) {
  return (
    <Modal label="Appearance and behavior settings" onClose={onClose} width={680}>
      <div className="ui-modal__header">
        <div>
          <span className="ui-modal__eyebrow">Lumen preferences</span>
          <h2 className="ui-modal__title">Appearance &amp; behavior</h2>
        </div>
        <IconButton label="Close settings" onClick={onClose}>
          <Icon as={X} />
        </IconButton>
      </div>
      <SettingsRow label="Theme" description="Applied to browser chrome immediately.">
        <SegmentedControl
          label="Theme"
          value={state.theme}
          options={themeOptions}
          onChange={(value) => bridge.dispatch({ type: 'setPreference', key: 'theme', value })}
        />
      </SettingsRow>
      <SettingsRow label="Layout" description="Choose how tabs and tools are arranged.">
        <SegmentedControl
          label="Layout"
          value={state.layout}
          options={layoutOptions}
          onChange={(value) => bridge.dispatch({ type: 'setPreference', key: 'layout', value })}
        />
      </SettingsRow>
      <SettingsRow label="Density" description="Compact rows leave more room for the page.">
        <SegmentedControl
          label="Density"
          value={state.density}
          options={densityOptions}
          onChange={(value) => bridge.dispatch({ type: 'setPreference', key: 'density', value })}
        />
      </SettingsRow>
      <SettingsRow label="Tracking protection" description="Engine-backed per-site policy.">
        <span className="settings-value"><Icon as={ShieldCheck} size="sm" /> Active · {state.engine.trackerCount ?? 'Unavailable'} blocked</span>
      </SettingsRow>
      <SettingsRow label="Memory saver" description="Automatic reclaim remains opt-in.">
        <span className="mono">Off by default</span>
      </SettingsRow>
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
