import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { Bookmark, Clock, Download, Route, Search, Settings, ShieldCheck, X } from 'lucide-react';
import type { BrowserBridge, BrowserState } from '../../types';
import { shellClasses, shellStyle } from '../browser/shellStyle';
import { Icon, IconButton, TextField } from '../../ui';

const browserPages = [
  ['settings', 'Settings', 'openSettings', Settings],
  ['downloads', 'Downloads', 'openDownloads', Download],
  ['privacy', 'Privacy & Security', 'openPrivacy', ShieldCheck],
  ['history', 'History', 'openHistory', Clock],
  ['bookmarks', 'Bookmarks', 'openBookmarks', Bookmark],
] as const;

export const pageMeta: Record<NonNullable<BrowserState['panelPage']>, { title: string; description: string }> = {
  settings: { title: 'Settings', description: 'Shape how Lumen looks and behaves. Websites keep their own appearance.' },
  downloads: { title: 'Downloads', description: 'Files in flight and everything you have saved.' },
  privacy: { title: 'Privacy & Security', description: 'Protection, permissions and the data sites leave behind.' },
  history: { title: 'History', description: 'Everything you have visited, grouped by day.' },
  bookmarks: { title: 'Bookmarks', description: 'Saved pages, organised by site.' },
};


export function PageTabs({ page, bridge }: { page: NonNullable<BrowserState['panelPage']>; bridge: BrowserBridge }) {
  return (
    <nav className="internal-tabs" aria-label="Browser pages">
      {browserPages.map(([id, label, type, PageIcon]) => (
        <button
          key={id}
          type="button"
          className="internal-tab"
          aria-current={id === page ? 'page' : undefined}
          onClick={() => bridge.dispatch({ type })}
        >
          <Icon as={PageIcon} size="sm" />
          <span>{label}</span>
        </button>
      ))}
    </nav>
  );
}

export function InternalPageShell({
  state,
  bridge,
  page,
  title,
  description,
  contentClassName = '',
  toolbar,
  children,
}: {
  state: BrowserState;
  bridge: BrowserBridge;
  page: NonNullable<BrowserState['panelPage']>;
  title: string;
  description: string;
  contentClassName?: string;
  toolbar?: ReactNode;
  children: (query: string) => ReactNode;
}) {
  const [query, setQuery] = useState('');
  const searchRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        searchRef.current?.focus();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <div className={shellClasses(state, `internal-page${state.minimalChrome ? ' top-flush' : ''}`)} style={shellStyle(state)}>
      <header className="internal-header">
        <div className="internal-brand">
          <span className="internal-logo"><Icon as={Route} size="sm" /></span>
          <div className="internal-heading">
            <h1>{title}</h1>
            <p>{description}</p>
          </div>
        </div>
        <PageTabs page={page} bridge={bridge} />
        <div className="internal-tools">
          <TextField
            inputRef={searchRef}
            containerClassName="internal-search"
            leading={<Icon as={Search} size="sm" />}
            trailing={<kbd>Ctrl K</kbd>}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={`Search ${title.toLowerCase()}`}
            aria-label={`Search ${title}`}
          />
          <IconButton label="Close page" className="internal-close" onClick={() => bridge.dispatch({ type: 'closeSettings' })}>
            <Icon as={X} size="sm" />
          </IconButton>
        </div>
      </header>
      {toolbar ? <div className="internal-toolbar">{toolbar}</div> : null}
      <div className={`internal-content ${contentClassName}`.trim()}>
        {children(query)}
      </div>
    </div>
  );
}
