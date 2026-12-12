import { useEffect, useRef, useState } from 'react';
import type { ChangeEvent } from 'react';
import { Check, ChevronRight, Database, Download, Lock, Monitor, Moon, Plus, RefreshCw, Route, Search, Settings, Shield, PanelRightClose, PanelRightOpen, ShieldCheck, SlidersHorizontal, Sun, Upload, X } from 'lucide-react';
import type { BrowserBridge, BrowserState } from '../../types';
import { DEFAULT_SEARCH_PROVIDER } from '../../addressSubmission';
import { shellClasses, shellStyle } from '../browser/shellStyle';
import { SearchEngineIcon, searchEngines } from '../browser/SearchEngineIcon';
import { Button, ColorPicker, Icon, IconButton, Picker, SegmentedControl, SettingsRow, Stepper, Switch, TextField } from '../../ui';
import { builtInWallpapers, dataRangeOptions, densityOptions, homeDisplayOptions, keyboardShortcutRows, layoutOptions, settingsSearchEntries, settingsSections, sideOptions, startupOptions, textSizeOptions, textSizeSteps, themeOptions, type SettingsSectionId } from './settingsData';
import { SettingCard, SettingsPreview, ShortcutRecorder, TextSizeStepper } from './SettingsComponents';
import { InternalPageShell, PageTabs, pageMeta } from '../pages/InternalPageShell';

export function SettingsChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
  const initialSection = new URLSearchParams(window.location.search).get('section');
  const [section, setSection] = useState<SettingsSectionId>(
    settingsSections.some((item) => item.id === initialSection) ? initialSection as SettingsSectionId : 'appearance',
  );
  const [query, setQuery] = useState('');
  const [previewOpen, setPreviewOpen] = useState(true);
  const [shortcutSearch, setShortcutSearch] = useState('');
  const [sessionName, setSessionName] = useState('');
  const [dataRange, setDataRange] = useState<'hour' | 'day' | 'week' | 'month' | 'all'>('all');
  const settingsFile = useRef<HTMLInputElement>(null);
  const currentProvider = state.searchProvider ?? DEFAULT_SEARCH_PROVIDER;
  const isPresetProvider = searchEngines.some((engine) => engine.url === currentProvider);
  const [customSearchEnabled, setCustomSearchEnabled] = useState(!isPresetProvider);
  const [customProvider, setCustomProvider] = useState(currentProvider);
  const customInputRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    setCustomProvider(currentProvider);
    if (!searchEngines.some((engine) => engine.url === currentProvider)) setCustomSearchEnabled(true);
  }, [currentProvider]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !(event.target instanceof HTMLInputElement)) {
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
    { value: 'custom', label: 'Custom', icon: <Icon as={Search} size="sm" /> },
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
    set('gestureLeft', 'none');
    set('gestureRight', 'none');
    set('gestureUp', 'none');
    set('gestureDown', 'none');
  };
  const currentWallpaper = state.homeWallpaper ?? '';
  const customWallpapers = state.customWallpapers ?? [];
  const favoritesMode = state.homeFavoritesMode ?? (state.homeShowFavorites === false ? 'off' : 'hover');
  const historyMode = state.homeHistoryMode ?? (state.homeShowHistory === false ? 'off' : 'hover');
  const sectionMatches = settingsSearchEntries.filter((entry) => {
    const haystack = `${entry.label} ${entry.hint} ${entry.section}`.toLowerCase();
    return haystack.includes(query.toLowerCase());
  });

  const renderHomePage = () => (
    <>
      <SettingCard title="Home content">
        <SettingsRow label="Favourites" description="Pinned bookmarks on the home page.">
          <SegmentedControl label="Favourites" value={favoritesMode} options={homeDisplayOptions} onChange={(value) => set('homeFavoritesMode', value)} />
        </SettingsRow>
        <SettingsRow label="History" description="Recently visited sites on the home page.">
          <SegmentedControl label="History" value={historyMode} options={homeDisplayOptions} onChange={(value) => set('homeHistoryMode', value)} />
        </SettingsRow>
      </SettingCard>
      <SettingCard title="Wallpaper" description="Royalty-free presets or an image of your own.">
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
            <button type="button" className="wallpaper-tile wallpaper-add" onClick={() => bridge.dispatch({ type: 'chooseWallpaper' })}>
              <Icon as={Plus} size="md" />
              <span className="wallpaper-label">Add image…</span>
            </button>
          </div>
        </div>
      </SettingCard>
    </>
  );

  const renderAppearance = () => (
    <>
      <SettingCard title="Theme" description="Applied to Lumen immediately; websites keep their own colours.">
        <div className="theme-cards" role="radiogroup" aria-label="Theme">
          {([
            { value: 'system', label: 'System', icon: Monitor, hint: 'Follow the desktop' },
            { value: 'light', label: 'Light', icon: Sun, hint: 'Matte paper' },
            { value: 'dark', label: 'Dark', icon: Moon, hint: 'Matte graphite' },
          ] as const).map((option) => (
            <button
              key={option.value}
              type="button"
              role="radio"
              aria-checked={state.theme === option.value}
              className={`theme-card theme-card--${option.value}${state.theme === option.value ? ' active' : ''}`}
              onClick={() => set('theme', option.value)}
            >
              <span className="theme-card__preview" aria-hidden="true">
                <i /><i /><i />
              </span>
              <span className="theme-card__label"><Icon as={option.icon} size="sm" />{option.label}</span>
              <small>{option.hint}</small>
            </button>
          ))}
        </div>
      </SettingCard>
      <SettingCard title="Accent and type">
        <SettingsRow label="Accent colour" description="Used for focus, selection and active controls.">
          <div className="accent-row">
            <ColorPicker value={state.accent} onChange={(value) => set('accent', value)} label="Custom accent colour" />
          </div>
        </SettingsRow>
        <SettingsRow label="Density" description="Row and control height without hiding information." stacked>
          <div className="choice-cards density-cards" role="radiogroup" aria-label="Density">
            {([
              { value: 'comfortable', label: 'Comfortable', hint: 'Roomy rows and generous spacing' },
              { value: 'compact', label: 'Compact', hint: 'More content at a glance' },
            ] as const).map((option) => (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={state.density === option.value}
                className={`choice-card${state.density === option.value ? ' active' : ''}`}
                onClick={() => set('density', option.value)}
              >
                <span className={`density-preview density-preview--${option.value}`} aria-hidden="true"><i /><i /><i /></span>
                <strong>{option.label}</strong>
                <small>{option.hint}</small>
              </button>
            ))}
          </div>
        </SettingsRow>
        <SettingsRow label="Text size" description="Changes interface type while websites keep their own." stacked>
          <TextSizeStepper value={state.textSize ?? 'default'} onChange={(value) => set('textSize', value)} />
        </SettingsRow>
      </SettingCard>
      <SettingCard title="Window and glass">
        <SettingsRow label="Translucent Lumen" description="Glass surfaces blur the content behind them.">
          <Switch checked={!!state.transparency} onChange={(value) => set('transparency', value)} label="Translucent Lumen" />
        </SettingsRow>
        <SettingsRow label="Rounded corners" description="Rounds all four outer window corners.">
          <Switch checked={roundedCorners} onChange={(value) => set('roundedCorners', value)} label="Rounded corners" />
        </SettingsRow>
      </SettingCard>
    </>
  );

  const renderStartup = () => (
    <>
      <SettingCard title="When Lumen starts">
        <SettingsRow label="Startup page" description="Restore the previous session or begin at the home page." stacked>
          <div className="choice-cards" role="radiogroup" aria-label="Startup page">
            {startupOptions.map((option) => (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={((state.restoreTabs ?? true) ? 'restore' : 'home') === option.value}
                className={`choice-card${((state.restoreTabs ?? true) ? 'restore' : 'home') === option.value ? ' active' : ''}`}
                onClick={() => set('restoreTabs', option.value === 'restore')}
              >
                <strong>{option.label}</strong>
                <small>{option.value === 'restore' ? 'Pick up where you left off.' : 'Always open a fresh home page.'}</small>
              </button>
            ))}
          </div>
        </SettingsRow>
      </SettingCard>
      <SettingCard title="Named sessions" description="Store tabs, groups and pinned state under a name.">
        <SettingsRow label="Save this session">
          <TextField aria-label="Session name" value={sessionName} onChange={(event) => setSessionName(event.target.value)} placeholder="Name this session" maxLength={40} />
          <Button variant="secondary" disabled={!sessionName.trim()} onClick={() => { bridge.dispatch({ type: 'saveNamedSession', name: sessionName.trim() }); setSessionName(''); }}>Save</Button>
        </SettingsRow>
        {(state.namedSessions ?? []).map((session) => (
          <SettingsRow key={session.name} label={session.name} description={`${session.tabs.length} tabs`}>
            <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'restoreNamedSession', name: session.name })}>Restore</Button>
            <Button variant="ghost" onClick={() => bridge.dispatch({ type: 'deleteNamedSession', name: session.name })}>Delete</Button>
          </SettingsRow>
        ))}
        {!(state.namedSessions ?? []).length ? <p className="inline-empty">No saved sessions yet.</p> : null}
      </SettingCard>
    </>
  );

  const renderTabs = () => (
    <>
      <SettingCard title="Tab layout">
        <SettingsRow label="Layout" description="Sidebar shows full titles; compact collapses the sidebar to icons." stacked>
          <div className="choice-cards" role="radiogroup" aria-label="Tab layout">
            {layoutOptions.map((option) => (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={state.layout === option.value}
                className={`choice-card${state.layout === option.value ? ' active' : ''}`}
                onClick={() => set('layout', option.value)}
              >
                <strong>{option.label}</strong>
                <small>{option.value === 'vertical' ? 'Tabs live in the sidebar.' : 'The rail collapses to icons.'}</small>
              </button>
            ))}
          </div>
        </SettingsRow>
        <SettingsRow label="Sidebar position">
          <SegmentedControl label="Sidebar position" value={state.sidebarSide} options={sideOptions} onChange={(value) => set('sidebarSide', value)} />
        </SettingsRow>
        <SettingsRow label="Recently closed tabs" description="Reopen the last closed tab, including its pinned and grouped state.">
          <Button variant="secondary" disabled={!state.recentlyClosedCount} onClick={() => bridge.dispatch({ type: 'restoreClosedTab' })}>
            <Icon as={RefreshCw} size="sm" /> Restore tab
          </Button>
        </SettingsRow>
      </SettingCard>
    </>
  );

  const renderSidebar = () => (
    <SettingCard title="Sidebar and chrome">
      <SettingsRow label="Minimal Lumen" description="Hides the sidebar and address bar until you hover the window edge.">
        <Switch checked={!!state.minimalChrome} onChange={(value) => set('minimalChrome', value)} label="Minimal Lumen" />
      </SettingsRow>
      <SettingsRow label="Sidebar width" description="Width of the expanded sidebar.">
        <Stepper label="Sidebar width" min={180} max={360} step={20} value={state.sidebarWidth ?? 240} onChange={(value) => set('sidebarWidth', value)} format={(value) => `${value}px`} />
      </SettingsRow>
      <SettingsRow label="Collapsed rail width" description="Width of the sidebar when collapsed.">
        <Stepper label="Collapsed rail width" min={28} max={64} step={4} value={state.sidebarCollapsedWidth ?? 36} onChange={(value) => set('sidebarCollapsedWidth', value)} format={(value) => `${value}px`} />
      </SettingsRow>
      <SettingsRow label="Expand on hover" description="Reveals the sidebar temporarily while the rail is collapsed.">
        <Switch checked={!!state.sidebarHover} onChange={(value) => set('sidebarHover', value)} label="Expand collapsed sidebar on hover" />
      </SettingsRow>
    </SettingCard>
  );

  const renderPrivacy = () => (
    <>
      <div className="stat-grid">
        <div className="stat-card">
          <span className="stat-card__icon"><Icon as={ShieldCheck} size="md" /></span>
          <div><small>Tracking protection</small><strong>{state.protectionEnabled ? 'Active' : 'Paused'}</strong></div>
        </div>
        <div className="stat-card">
          <span className="stat-card__icon"><Icon as={Shield} size="md" /></span>
          <div><small>Trackers blocked</small><strong>{state.engine.trackerCount ?? '—'}</strong></div>
        </div>
        <div className="stat-card">
          <span className="stat-card__icon"><Icon as={Lock} size="md" /></span>
          <div><small>Sandboxed renderer</small><strong>{state.engine.sandbox ? 'On' : 'Unavailable'}</strong></div>
        </div>
        <div className="stat-card">
          <span className="stat-card__icon"><Icon as={Database} size="md" /></span>
          <div><small>Active site</small><strong>{state.activeSite ?? 'None'}</strong></div>
        </div>
      </div>
      <SettingCard title="Protection">
        <SettingsRow label="Tracking protection" description="Protection applies to eligible pages as they load.">
          <Switch checked={!!state.protectionEnabled} onChange={(enabled) => bridge.dispatch({ type: 'setProtectionEnabled', enabled })} label="Tracking protection" />
        </SettingsRow>
        {state.activeSite ? (
          <SettingsRow label={`Exception for ${state.activeSite}`} description="Allow this site to load without filtering.">
            <Switch checked={!!state.protectionExceptions?.includes(state.activeSite)} onChange={(enabled) => bridge.dispatch({ type: 'setSiteProtectionException', site: state.activeSite!, enabled })} label="Disable protection for this site" />
          </SettingsRow>
        ) : null}
      </SettingCard>
      {state.activeSite ? (
        <SettingCard title="Site permissions" description={`Permissions for ${state.activeSite}.`}>
          {(['camera', 'microphone', 'location', 'notifications'] as const).map((permission) => {
            const allowed = !!state.sitePermissions?.some((item) => item.site === state.activeSite && item.permission === permission && item.allowed);
            const label = permission[0].toUpperCase() + permission.slice(1);
            return (
              <SettingsRow key={permission} label={label} description="Blocked by default unless allowed for this site.">
                <Switch checked={allowed} onChange={(enabled) => bridge.dispatch({ type: 'setSitePermission', site: state.activeSite!, permission, allowed: enabled })} label={`${label} for ${state.activeSite}`} />
              </SettingsRow>
            );
          })}
        </SettingCard>
      ) : null}
      <SettingCard title="Data" description="Clear history, cookies, site storage and cached files.">
        <SettingsRow label="Clear browsing data">
          <Picker label="Time range" value={dataRange} options={dataRangeOptions} onChange={setDataRange} />
          <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'clearBrowsingData', range: dataRange })}>Clear data</Button>
        </SettingsRow>
        <SettingsRow label="Site data" description="Inspect and clear stored data for websites.">
          <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'openSiteData' })}>Inspect site data</Button>
        </SettingsRow>
      </SettingCard>
    </>
  );

  const renderKeyboard = () => (
    <SettingCard title="Keyboard shortcuts" description="Focus a field and press Ctrl or Alt with a key.">
      <SettingsRow label="Find a shortcut">
        <TextField aria-label="Search keyboard shortcuts" placeholder="Search shortcuts" value={shortcutSearch} onChange={(event) => setShortcutSearch(event.target.value)} />
      </SettingsRow>
      {keyboardShortcutRows.filter(([, label]) => label.toLowerCase().includes(shortcutSearch.toLowerCase())).map(([key, label, fallback]) => {
        const prefKey = `shortcut${key[0].toUpperCase()}${key.slice(1)}`;
        return (
          <SettingsRow key={key} label={label} description="Use Ctrl or Alt with a key.">
            <ShortcutRecorder label={`${label} shortcut`} value={state.keyboardShortcuts?.[key] ?? fallback} onChange={(value) => set(prefKey, value)} />
          </SettingsRow>
        );
      })}
    </SettingCard>
  );

  const renderGestures = () => (
    <>
      <SettingCard title="Trackpad and pointer gestures" description="Swipe with two fingers or drag with the right button. The toast confirms each action.">
        {(['left', 'right', 'up', 'down'] as const).map((direction) => {
          const key = `gesture${direction[0].toUpperCase()}${direction.slice(1)}`;
          return (
            <SettingsRow key={direction} label={`Swipe ${direction}`} description={direction === 'left' || direction === 'right' ? 'Two-finger horizontal swipe or right-button drag.' : 'Two-finger vertical swipe or right-button drag.'}>
              <Picker label={`${direction} gesture`} value={state.gestures?.[direction] ?? 'none'} options={gestureActionOptions} onChange={(value) => set(key, value)} />
            </SettingsRow>
          );
        })}
      </SettingCard>
      <SettingCard title="Suggested defaults">
        <SettingsRow label="Restore sensible gestures" description="Left goes back, right goes forward, up opens a tab and down closes it.">
          <Button variant="secondary" onClick={() => {
            set('gestureLeft', 'back');
            set('gestureRight', 'forward');
            set('gestureUp', 'newTab');
            set('gestureDown', 'closeTab');
          }}>Apply defaults</Button>
        </SettingsRow>
        <SettingsRow label="Turn all gestures off">
          <Button variant="ghost" onClick={() => {
            set('gestureLeft', 'none');
            set('gestureRight', 'none');
            set('gestureUp', 'none');
            set('gestureDown', 'none');
          }}>Disable gestures</Button>
        </SettingsRow>
      </SettingCard>
    </>
  );

  const renderImportExport = () => (
    <SettingCard title="Move your data">
      <SettingsRow label="Browser settings" description="Appearance, layout, home page, startup and search preferences.">
        <input ref={settingsFile} type="file" accept="application/json,.json" hidden onChange={importSettings} />
        <Button variant="secondary" onClick={() => settingsFile.current?.click()}><Icon as={Upload} size="sm" /> Import</Button>
        <Button variant="secondary" onClick={exportSettings}><Icon as={Download} size="sm" /> Export</Button>
      </SettingsRow>
      <SettingsRow label="Bookmarks" description="Import or export in JSON and browser bookmark HTML formats.">
        <Button variant="secondary" onClick={() => bridge.dispatch({ type: 'openBookmarks' })}>Manage bookmarks</Button>
      </SettingsRow>
    </SettingCard>
  );

  const renderAccessibility = () => (
    <SettingCard title="Comfort">
      <SettingsRow label="Reduce interface motion" description="Limit transitions and animated interface movement.">
        <Switch checked={!!state.reduceMotion} onChange={(value) => set('reduceMotion', value)} label="Reduce interface motion" />
      </SettingsRow>
      <SettingsRow label="Increase interface contrast" description="Strengthen text and control boundaries across Lumen.">
        <Switch checked={!!state.highContrast} onChange={(value) => set('highContrast', value)} label="Increase interface contrast" />
      </SettingsRow>
      <SettingsRow label="Clear keyboard focus" description="Add a stronger outline to the control reached by keyboard.">
        <Switch checked={!!state.strongFocus} onChange={(value) => set('strongFocus', value)} label="Clear keyboard focus" />
      </SettingsRow>
    </SettingCard>
  );

  const renderSection = () => {
    switch (section) {
      case 'appearance': return renderAppearance();
      case 'home-page': return renderHomePage();
      case 'startup': return renderStartup();
      case 'tabs': return renderTabs();
      case 'sidebar': return renderSidebar();
      case 'privacy': return renderPrivacy();
      case 'keyboard': return renderKeyboard();
      case 'gestures': return renderGestures();
      case 'import-export': return renderImportExport();
      case 'accessibility': return renderAccessibility();
      default: return renderAppearance();
    }
  };

  return (
    <div className={shellClasses(state, `internal-page settings-shell${state.minimalChrome ? ' top-flush' : ''}`)} style={shellStyle(state)}>
      <header className="internal-header">
        <div className="internal-brand">
          <span className="internal-logo"><Icon as={Route} size="sm" /></span>
          <div className="internal-heading">
            <h1>Settings</h1>
            <p>{pageMeta.settings.description}</p>
          </div>
        </div>
        <PageTabs page="settings" bridge={bridge} />
        <div className="internal-tools">
          <TextField
            containerClassName="internal-search"
            leading={<Icon as={Search} size="sm" />}
            trailing={<kbd>Ctrl K</kbd>}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Search settings"
            aria-label="Search settings"
          />
          <IconButton label="Close Settings" className="internal-close" onClick={() => bridge.dispatch({ type: 'closeSettings' })}>
            <Icon as={X} size="sm" />
          </IconButton>
        </div>
      </header>
      <div className={`settings-workspace${previewOpen ? '' : ' preview-collapsed'}`}>
        <aside className="settings-rail" aria-label="Settings categories">
          {settingsSections.map((item) => (
            <button
              key={item.id}
              type="button"
              className="settings-rail__item"
              aria-current={section === item.id && !query ? 'page' : undefined}
              onClick={() => { setSection(item.id); setQuery(''); }}
            >
              <Icon as={item.icon} size="sm" />
              <span>{item.label}</span>
            </button>
          ))}
          <div className="settings-rail__footer">
            <Button variant="ghost" className="settings-reset" onClick={reset}>Restore defaults</Button>
          </div>
        </aside>
        <div className="settings-body">
          {query ? (
            <div className="settings-results">
              <div className="settings-results__head">
                <h2>Results for “{query}”</h2>
                <span>{sectionMatches.length} settings</span>
              </div>
              {sectionMatches.map((entry) => (
                <button
                  key={`${entry.section}-${entry.label}`}
                  type="button"
                  className="settings-result"
                  onClick={() => { setSection(entry.section); setQuery(''); }}
                >
                  <span className="settings-result__icon"><Icon as={settingsSections.find((item) => item.id === entry.section)?.icon ?? SlidersHorizontal} size="sm" /></span>
                  <span className="settings-result__text"><strong>{entry.label}</strong><small>{entry.hint}</small></span>
                  <span className="settings-result__section">{settingsSections.find((item) => item.id === entry.section)?.label}</span>
                  <Icon as={ChevronRight} size="sm" />
                </button>
              ))}
              {!sectionMatches.length ? <p className="inline-empty">No settings match that search.</p> : null}
            </div>
          ) : (
            <>
              <header className="settings-body__head">
                <div>
                  <span className="eyebrow">{settingsSections.find((item) => item.id === section)?.label}</span>
                  <h2>{settingsSections.find((item) => item.id === section)?.label}</h2>
                </div>
                <IconButton
                  label={previewOpen ? 'Hide live preview' : 'Show live preview'}
                  className="preview-toggle"
                  onClick={() => setPreviewOpen((open) => !open)}
                >
                  <Icon as={previewOpen ? PanelRightClose : PanelRightOpen} size="sm" />
                </IconButton>
              </header>
              <div className="settings-section-stack">{renderSection()}</div>
            </>
          )}
        </div>
        {previewOpen ? (
          <aside className="settings-preview-rail" aria-label="Live preview">
            <div className="settings-preview-head">
              <span>Live preview</span>
              <IconButton label="Hide live preview" size="sm" onClick={() => setPreviewOpen(false)}>
                <Icon as={PanelRightClose} size="xs" />
              </IconButton>
            </div>
            <SettingsPreview state={state} />
            <p className="preview-note">Preview reflects theme, accent, density, text size and glass settings.</p>
          </aside>
        ) : null}
      </div>
    </div>
  );
}
