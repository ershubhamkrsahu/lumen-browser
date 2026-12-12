import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight, Ellipsis, Lock, Minus, RotateCw, Square, X } from 'lucide-react';
import type { BrowserBridge, BrowserState } from '../../types';
import { addressSubmission, looksLikeSearchQuery } from '../../addressSubmission';
import { SearchEngineIcon, matchSearchEngine } from './SearchEngineIcon';
import { shellClasses, shellStyle } from './shellStyle';
import { Icon, IconButton, TextField } from '../../ui';

export function ToolbarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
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
