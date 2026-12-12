import { Search } from 'lucide-react';
import { DEFAULT_SEARCH_PROVIDER } from '../../addressSubmission';
import { Icon } from '../../ui';

export const searchEngines = [
  { id: 'duckduckgo', name: 'DuckDuckGo', url: 'https://duckduckgo.com/?q={query}' },
  { id: 'google', name: 'Google', url: 'https://www.google.com/search?q={query}' },
  { id: 'brave', name: 'Brave', url: 'https://search.brave.com/search?q={query}' },
  { id: 'startpage', name: 'Startpage', url: 'https://www.startpage.com/sp/search?query={query}' },
  { id: 'kagi', name: 'Kagi', url: 'https://kagi.com/search?q={query}' },
  { id: 'bing', name: 'Bing', url: 'https://www.bing.com/search?q={query}' },
] as const;


export function matchSearchEngine(provider?: string) {
  const value = (provider ?? DEFAULT_SEARCH_PROVIDER).toLowerCase();
  return searchEngines.find((engine) => value.includes(engine.id)) ?? null;
}

export function SearchEngineIcon({ provider }: { provider?: string }) {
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
