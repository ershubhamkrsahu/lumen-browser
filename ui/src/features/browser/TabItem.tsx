import { useEffect, useRef, useState } from 'react';
import type { CSSProperties } from 'react';
import { AudioLines, Compass, Ellipsis, Globe, Settings, X } from 'lucide-react';
import type { BrowserBridge, BrowserTab } from '../../types';
import { activeTabJustBecameInactive } from '../../tabMenuState';
import { Button, Icon, IconButton, MenuItem, Popover, TextField } from '../../ui';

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

export function TabItem({ tab, bridge, onActivate, onClose }: { tab: BrowserTab; bridge: BrowserBridge; onActivate: () => void; onClose: () => void }) {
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
