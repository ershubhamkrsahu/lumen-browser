import { useState } from 'react';
import { Download, Ellipsis, PanelLeftClose, PanelLeftOpen, Plus, Settings } from 'lucide-react';
import type { BrowserBridge, BrowserState, BrowserTab } from '../../types';
import { TabItem } from './TabItem';
import { shellClasses, shellStyle } from './shellStyle';
import { Button, Icon, IconButton } from '../../ui';

export function SidebarChrome({ state, bridge }: { state: BrowserState; bridge: BrowserBridge }) {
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
